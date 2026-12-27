package com.slotbridge.saves;

import java.io.*;
import java.net.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import java.security.*;
import java.security.cert.X509Certificate;
import java.util.*;
import javax.net.ssl.SSLContext;
import sun.security.tools.keytool.CertAndKeyGen;
import sun.security.x509.X500Name;

/** One interactive session. Only the front end owns the active save files. */
public final class SlotMuseum {
    static final BufferedReader input = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
    static void event(String stage, String message) {
        System.out.println(stage + "\t" + message.replaceAll("[\\p{Cntrl}]", " ")); System.out.flush();
    }
    static boolean approval(String stage, String info) {
        ReviewTrace.log("waiting_local " + stage);
        event(stage, info);
        try {
            boolean ok = stage.equals(input.readLine());
            ReviewTrace.log("local " + stage + " accepted=" + ok);
            return ok;
        } catch (IOException err) { return false; }
    }
    static void write(Path path, byte[] bytes) throws IOException {
        Files.createDirectories(path.getParent());
        Path staged = Files.createTempFile(path.getParent(), "write-", ".tmp");
        try {
            try(FileOutputStream out = new FileOutputStream(staged.toFile())) {
                out.write(bytes); out.getFD().sync();
            }
            Files.move(staged, path, StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING);
        } finally { Files.deleteIfExists(staged); }
    }
    static String hash(byte[] bytes) throws Exception {
        return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes));
    }
    static String peerKey(String id) {
        try { return hash(id.getBytes(StandardCharsets.UTF_8)); }
        catch (Exception e) { throw new IllegalStateException(e); }
    }
    static byte[] read(Path p, int limit) throws IOException {
        try(InputStream in=Files.newInputStream(p)) {
            byte[] raw = in.readNBytes(limit+1);
            if(raw.length>limit) throw new IOException("存档记录过大");
            return raw;
        }
    }
    static class Archive implements MuseumLanSync.Archive {
        final Path path;
        Archive(Path path) { this.path=path; }
        byte[] load(String name) throws Exception {
            Path p=path.resolve(name);
            try { return read(p,32*1024*1024); } catch(NoSuchFileException e) { return null; }
        }
        private Path scopeFile() { return path.resolveSibling("single-round-user-scope.json"); }
        public TreeSet<String> loadExclusions() throws Exception {
            TreeSet<String> result = new TreeSet<>();
            try {
                byte[] raw = read(scopeFile(), 16 * 1024 * 1024);
                org.json.JSONArray array = new org.json.JSONArray(new String(raw, StandardCharsets.UTF_8));
                for (int i = 0; i < array.length(); i++) result.add(array.getString(i));
            } catch (NoSuchFileException firstUse) {}
            return result;
        }
        public void saveExclusions(TreeSet<String> keys) throws Exception {
            org.json.JSONArray array = new org.json.JSONArray();
            for (String key : keys) array.put(key);
            write(scopeFile(), array.toString().getBytes(StandardCharsets.UTF_8));
        }
        public byte[] loadProgress() throws Exception { return load("progress"); }
        public byte[] loadHistory() throws Exception { return load("history"); }
        public void saveProgress(byte[] raw) throws Exception { write(path.resolve("progress"),raw); }
        public void saveHistory(byte[] raw) throws Exception { write(path.resolve("history"),raw); }
    }
    static MuseumLanTransport.Listener listen(Path config, InterfaceAddress link) throws Exception {
        Path identity=config.resolve("identity.p12");
        KeyStore keys=KeyStore.getInstance("PKCS12");
        // This removable card owns the identity; the file is local and never shipped.
        char[] pass={};
        try(InputStream in=Files.newInputStream(identity)) { keys.load(in,pass); }
        catch(NoSuchFileException missing) {
            keys.load(null,pass);
            CertAndKeyGen pair=new CertAndKeyGen("EC","SHA256withECDSA");
            pair.generate("secp256r1");
            X509Certificate cert=pair.getSelfCertificate(new X500Name("CN=Slot RGSP"),
                new Date(1577836800000L), 60L*365*24*3600);
            keys.setKeyEntry("slot",pair.getPrivateKey(),pass,new X509Certificate[]{cert});
            ByteArrayOutputStream out=new ByteArrayOutputStream(); keys.store(out,pass);
            write(identity,out.toByteArray());
        }
        X509Certificate cert=(X509Certificate)keys.getCertificate("slot");
        SSLContext tls=MuseumLanTransport.tls((PrivateKey)keys.getKey("slot",pass),cert);
        String id=UUID.nameUUIDFromBytes(cert.getPublicKey().getEncoded()).toString();
        MuseumLanTransport.Pins pins=new MuseumLanTransport.Pins() {
            public String load(String peer) {
                Path p=config.resolve("peers").resolve(peerKey(peer));
                try { return new String(read(p,64),StandardCharsets.US_ASCII); }
                catch(NoSuchFileException e){return null;}
                catch(IOException e){throw new UncheckedIOException(e);}
            }
            public void remember(String peer,String print) throws IOException {
                String old=load(peer);
                if(old!=null && !old.equals(print)) throw new IOException("对端设备身份已改变");
                if(old==null) write(config.resolve("peers").resolve(peerKey(peer)),print.getBytes(StandardCharsets.US_ASCII));
            }
        };
        String label=System.getProperty("slot.bindAddress")==null?"Slot RGSP":"Slot Lite PC";
        return new MuseumLanTransport.Listener(tls,id,label,pins,link.getAddress(),link.getNetworkPrefixLength());
    }
    static InterfaceAddress wifi() throws IOException {
        String requested=System.getProperty("slot.bindAddress");
        for(NetworkInterface nic: Collections.list(NetworkInterface.getNetworkInterfaces())) {
            if(!nic.isUp() || (requested==null && !nic.getName().equals("wlan0"))) continue;
            for(InterfaceAddress a:nic.getInterfaceAddresses())
                if(a.getAddress() instanceof Inet4Address && a.getAddress().isSiteLocalAddress()
                    && (requested==null || a.getAddress().getHostAddress().equals(requested))) return a;
        }
        if(requested!=null) throw new IOException("电脑 IP "+requested+" 已不可用，请返回重新选择");
        throw new IOException("请先在 RGSP 连接家庭 Wi-Fi，再重新进入");
    }
    static void run(Path config, Path stage, String sha, long size, boolean send, InterfaceAddress address) throws Exception {
        ReviewTrace.log("start R5-single2 direction=" + (send ? "slot_to_aya" : "aya_to_slot"));
        try(MuseumLanTransport.Listener l=listen(config,address)) {
            event("ADDRESS", l.host+":"+l.port);
            try(MuseumLanTransport.Session s=l.accept()) {
                if(!approval("PAIR",s.code)) throw new IOException("已取消配对");
                ReviewTrace.log("waiting_peer_pair");
                s.confirm(s.code);
                ReviewTrace.log("pair_complete");
                event("WIFI", "正在核对 AYASpace 游戏清单…");
                Archive archive=new Archive(config.resolve("archive").resolve(peerKey(s.peerId)).resolve(sha+"-"+size));
                MuseumLanSync.transfer(s,sha,size,send?read(stage.resolve("out.sav"),131072):null,
                    (title,detail)->approval("PLAN",title),
                    raw->{write(stage.resolve("in.sav"),raw);
                        if(!approval("APPLY","正在写入 RGSP"))throw new IOException("RGSP 未能写入存档");},archive);
                event("DONE",send?"已发送，AYASpace 已确认传输":"已接收，下次从游戏内读档");
            }
        }
    }
    public static void main(String[] args) {
        try {
            if(args.length==3 && args[2].equals("batch")) { BatchMuseum.run(Path.of(args[0]),Path.of(args[1]),wifi());return; }
            run(Path.of(args[0]),Path.of(args[1]),args[2],Long.parseLong(args[3]),args[4].equals("send"),wifi());
        } catch(MuseumLanSync.AlreadyCurrent ok) { event("DONE",ok.getMessage()); }
        catch(Exception err) {err.printStackTrace(System.err); event("ERROR",Objects.toString(err.getMessage(),err.getClass().getSimpleName()));System.exit(1);}
    }
}
