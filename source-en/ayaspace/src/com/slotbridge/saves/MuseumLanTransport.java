package com.slotbridge.saves;

import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.security.*;
import java.security.cert.CertificateException;
import java.security.cert.X509Certificate;
import java.security.spec.ECGenParameterSpec;
import java.util.*;
import java.util.concurrent.*;
import javax.net.ssl.*;
import javax.security.auth.x500.X500Principal;

/** A single, user-approved Pocket Museum LAN session. Call blocking operations off the UI thread. */
public final class MuseumLanTransport {
    private static final String ALIAS = "slot-save-bridge-lan-v1";
    private static final String LABEL = "Slot 存档助手";
    private static final int CONTROL_LIMIT = 16 * 1024 * 1024, UNIT_LIMIT = 33619968;
    private static final ScheduledExecutorService TIMER =
        Executors.newSingleThreadScheduledExecutor(r -> { Thread t = new Thread(r, "slot-lan-timeouts"); t.setDaemon(true); return t; });

    interface Pins {
        String load(String peer);
        void remember(String peer, String fingerprint) throws IOException;
    }

    static SSLContext tls(final PrivateKey key, final X509Certificate cert) throws Exception {
        X509ExtendedKeyManager identity = new X509ExtendedKeyManager() {
            boolean supported(String t) { return key.getAlgorithm().equalsIgnoreCase(t); }
            public String[] getClientAliases(String type, Principal[] issuers) { return supported(type) ? new String[]{ALIAS} : null; }
            public String chooseClientAlias(String[] types, Principal[] issuers, Socket socket) {
                if (types != null) for (String t : types) if (supported(t)) return ALIAS;
                return null;
            }
            public String[] getServerAliases(String type, Principal[] issuers) { return getClientAliases(type,issuers); }
            public String chooseServerAlias(String type, Principal[] issuers, Socket socket) { return supported(type) ? ALIAS : null; }
            public String chooseEngineClientAlias(String[] types, Principal[] issuers, SSLEngine engine) {
                return chooseClientAlias(types,issuers,null);
            }
            public String chooseEngineServerAlias(String type, Principal[] issuers, SSLEngine engine) {
                return chooseServerAlias(type,issuers,null);
            }
            public X509Certificate[] getCertificateChain(String alias) { return ALIAS.equals(alias) ? new X509Certificate[]{cert} : null; }
            public PrivateKey getPrivateKey(String alias) { return ALIAS.equals(alias) ? key : null; }
        };
        // TLS proves possession of the peer key. Users authorize its fingerprint
        // on both screens before this class releases any save or control bytes.
        X509TrustManager pairing = new X509TrustManager() {
            private void check(X509Certificate[] chain) throws CertificateException {
                if (chain == null || chain.length != 1) throw new CertificateException("需要单张自签配对证书");
                try { chain[0].checkValidity(); chain[0].verify(chain[0].getPublicKey()); }
                catch (GeneralSecurityException e) { throw new CertificateException(e); }
            }
            public void checkClientTrusted(X509Certificate[] c,String t) throws CertificateException { check(c); }
            public void checkServerTrusted(X509Certificate[] c,String t) throws CertificateException { check(c); }
            public X509Certificate[] getAcceptedIssuers() { return new X509Certificate[0]; }
        };
        SSLContext context = SSLContext.getInstance("TLS");
        context.init(new KeyManager[]{identity}, new TrustManager[]{pairing}, new SecureRandom());
        return context;
    }

    static InetAddress lanAddress(String host) throws IOException {
        if (host == null || !(host.matches("[0-9]+(\\.[0-9]+){3}") ||
                (host.contains(":") && host.matches("[A-Fa-f0-9:]+(%[A-Za-z0-9_.-]{1,32})?"))))
            throw new IOException("请输入对端显示的局域网 IP");
        InetAddress addr = InetAddress.getByName(host);
        boolean ula = addr instanceof Inet6Address && (addr.getAddress()[0] & 0xfe) == 0xfc;
        if (!(addr.isSiteLocalAddress() || addr.isLoopbackAddress() || addr.isLinkLocalAddress() || ula))
            throw new IOException("只可连接局域网地址");
        return addr;
    }

    static boolean sameNetwork(InetAddress local, int prefix, InetAddress peer) {
        byte[] a=local.getAddress(), b=peer.getAddress();
        if (a.length!=b.length || prefix<=0 || prefix>a.length*8) return false;
        for (int i=0;i<prefix/8;i++) if (a[i]!=b[i]) return false;
        int bits=prefix%8;
        return bits==0 || ((a[prefix/8]^b[prefix/8]) & (0xff << (8-bits)))==0;
    }

    public static final class Listener implements Closeable {
        public final String host;
        public final int port;
        private final SSLServerSocket server;
        private final String id, label;
        private final Pins pins;
        private final InetAddress local;
        private final int prefix;
        private final ScheduledFuture<?> expire;
        private SSLSocket pending;
        private boolean closed, accepting;

        Listener(SSLContext tls,String id,String label,Pins pins,InetAddress local,int prefix) throws IOException {
            if (local.isAnyLocalAddress()) throw new IOException("需要明确的 Wi-Fi 地址");
            this.id=id; this.label=label; this.pins=pins; this.local=local; this.prefix=prefix;
            this.server=(SSLServerSocket)tls.getServerSocketFactory().createServerSocket(0,1,local);
            this.host=local.getHostAddress(); this.port=server.getLocalPort();
            this.expire=deadline(this,90);
        }
        public Session accept() throws Exception {
            synchronized(this) {
                if (closed || accepting) throw new IOException("本次等待已结束");
                accepting=true;
            }
            try {
                SSLSocket client=(SSLSocket)server.accept();
                synchronized(this) {
                    if (closed) { client.close(); throw new IOException("本次等待已结束"); }
                    pending=client;
                }
                server.close();
                if (!sameNetwork(local,prefix,client.getInetAddress())) throw new IOException("连接来自其他网段");
                Session session=handshake(client,true,id,label,pins);
                synchronized(this) {
                    if (closed) { session.close(); throw new IOException("本次等待已结束"); }
                    pending=null;
                }
                return session;
            } finally { close(); }
        }
        public synchronized void close() throws IOException {
            closed=true; expire.cancel(false);
            try { server.close(); } finally { if (pending!=null) pending.close(); }
        }
    }

    private static ScheduledFuture<?> deadline(final Closeable obj, int seconds) {
        return TIMER.schedule(() -> { try { obj.close(); } catch(IOException ignored) {} }, seconds, TimeUnit.SECONDS);
    }

    static Session handshake(SSLSocket socket, boolean server, String id, String name, Pins pins) throws Exception {
        ScheduledFuture<?> timer = deadline(socket,15);
        try {
            List<String> protocols = new ArrayList<>();
            for (String p : socket.getSupportedProtocols()) if ("TLSv1.2".equals(p) || "TLSv1.3".equals(p)) protocols.add(p);
            socket.setEnabledProtocols(protocols.toArray(new String[0]));
            socket.setUseClientMode(!server);
            if (server) socket.setNeedClientAuth(true);
            socket.setSoTimeout(10000);
            socket.startHandshake();
            SSLSession session = socket.getSession();
            String other = digest(session.getPeerCertificates()[0].getPublicKey().getEncoded());
            String own = digest(session.getLocalCertificates()[0].getPublicKey().getEncoded());
            if (own.equals(other)) throw new IOException("对端不能是本机");
            DataInputStream in = new DataInputStream(socket.getInputStream());
            DataOutputStream out = new DataOutputStream(socket.getOutputStream());
            ByteArrayOutputStream buffer = new ByteArrayOutputStream();
            DataOutputStream hello = new DataOutputStream(buffer);
            hello.writeInt(2); hello.writeUTF(id); hello.writeUTF(name);
            out.writeInt(buffer.size()); buffer.writeTo(out); out.flush();
            int n = in.readInt();
            if (n <= 0 || n > 8192) throw new IOException("配对信息长度无效");
            byte[] bytes = new byte[n]; in.readFully(bytes);
            DataInputStream reply = new DataInputStream(new ByteArrayInputStream(bytes));
            if (reply.readInt() != 2) throw new IOException("未支持的局域网协议版本");
            String peer = reply.readUTF(), label = reply.readUTF();
            if (peer.trim().isEmpty() || id.equals(peer) || peer.length()>256 || label.length()>128 || reply.available()!=0 ||
                hasControls(peer) || hasControls(label)) throw new IOException("对端身份无效");
            String pin = pins.load(peer);
            if (pin != null && !pin.equals(other)) throw new IOException("对端配对密钥已变更");
            String[] ordered = {own, other}; Arrays.sort(ordered);
            String hash = digest(("pocket-museum-lan-pair-v1\n"+ordered[0]+"\n"+ordered[1]).getBytes(StandardCharsets.US_ASCII));
            StringBuilder code = new StringBuilder(39);
            for (int i=0;i<32;i+=4) { if(i>0)code.append('-'); code.append(hash,i,i+4); }
            socket.setSoTimeout(120000);
            return new Session(socket,in,out,pins,id,peer,label,other,code.toString(),server);
        } catch (Exception e) { socket.close(); throw e; }
        finally { timer.cancel(false); }
    }

    private static boolean hasControls(String s) {
        for (int i=0;i<s.length();i++) if (Character.isISOControl(s.charAt(i)) || Character.getType(s.charAt(i)) == Character.FORMAT) return true;
        return false;
    }

    private static String digest(byte[] bytes) throws GeneralSecurityException {
        StringBuilder out = new StringBuilder(64);
        for(byte b:MessageDigest.getInstance("SHA-256").digest(bytes)) {
            out.append(Character.forDigit((b&255)>>>4,16)); out.append(Character.forDigit(b&15,16));
        }
        return out.toString();
    }

    public static final class Session implements Closeable {
        public final String selfId, peerId, peerName, code;
        public final boolean server;
        private final String peerKey;
        private final SSLSocket socket;
        private final DataInputStream in;
        private final DataOutputStream out;
        private final Pins pins;
        private final ScheduledFuture<?> lifetime;
        private volatile boolean confirmed;

        Session(SSLSocket s,DataInputStream in,DataOutputStream out,Pins pins,String id,String peer,String name,String key,String code,boolean server) {
            this.socket=s; this.in=in; this.out=out; this.pins=pins; this.selfId=id; this.peerId=peer;
            this.peerName=name; this.peerKey=key; this.code=code; this.server=server;
            this.lifetime=deadline(s,900);
        }
        /** Call only from the user's explicit match confirmation on the assistant screen. */
        public synchronized void confirm(String shownCode) throws IOException {
            if (confirmed || socket.isClosed()) throw new IOException("配对会话不可用");
            ScheduledFuture<?> timer=deadline(socket,120);
            try {
                if (!code.equals(shownCode)) throw new IOException("本机核对码不一致");
                byte[] expected=code.getBytes(StandardCharsets.US_ASCII);
                out.writeInt(1); out.writeInt(expected.length); out.write(expected); out.flush();
                if (in.readInt()!=1 || in.readInt()!=expected.length) throw new IOException("对端未确认配对");
                byte[] remote=new byte[expected.length]; in.readFully(remote);
                if(!MessageDigest.isEqual(remote,expected)) throw new IOException("两端核对码不一致");
                pins.remember(peerId,peerKey); confirmed=true;
            } catch(IOException e) { close(); throw e; }
            finally { timer.cancel(false); }
        }
        private void ready(int kind) throws IOException {
            if (!confirmed || socket.isClosed()) throw new IOException("双方确认配对后才能传输");
            if (kind<2 || (kind>6 && kind!=8)) throw new IOException("消息类别无效");
        }
        public byte[] readFrame(int expectedKind, int maxBytes) throws IOException {
            ready(expectedKind);
            int limit=Math.min(maxBytes, expectedKind==4?UNIT_LIMIT:CONTROL_LIMIT);
            synchronized(in) {
                ScheduledFuture<?> timer=deadline(socket,120);
                try {
                    int kind, n;
                    do {
                        ReviewTrace.log("wait_frame=" + expectedKind);
                        kind=in.readInt();
                        if (kind==6) throw new IOException("对端已取消本次同步");
                        n=in.readInt();
                        ReviewTrace.log("frame expected=" + expectedKind + " received=" + kind + " length=" + n);
                        if(kind==8 && n!=0) throw new IOException("心跳消息长度无效");
                    } while (kind==8 && kind!=expectedKind);
                    if (kind!=expectedKind || n<0 || n>limit) throw new IOException("对端消息类别或长度不符");
                    byte[] bytes=new byte[n]; in.readFully(bytes);
                    ReviewTrace.log("read_complete kind=" + kind);
                    return bytes;
                } catch(IOException e) { close();throw e; }
                finally {timer.cancel(false);}
            }
        }
        public void writeFrame(int kind,byte[] data) throws IOException {
            ready(kind);
            if(data==null || data.length>(kind==4?UNIT_LIMIT:CONTROL_LIMIT) || (kind==8 && data.length!=0)) throw new IOException("消息长度无效");
            synchronized(out) {
                ScheduledFuture<?> timer=deadline(socket,60);
                try {
                    ReviewTrace.log("write_begin kind=" + kind + " length=" + data.length);
                    out.writeInt(kind);out.writeInt(data.length);out.write(data);out.flush();
                    ReviewTrace.log("write_complete kind=" + kind);
                }
                catch(IOException e) { close();throw e; }
                finally {timer.cancel(false);}
            }
        }
        public void close() throws IOException { lifetime.cancel(false); socket.close(); }
    }
    private MuseumLanTransport() {}
}

