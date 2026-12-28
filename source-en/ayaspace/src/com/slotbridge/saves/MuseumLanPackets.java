package com.slotbridge.saves;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;
import org.json.JSONObject;

/** Transfers the agreed GBA progress and its own byte-preserved backup archive after plan confirmation. */
final class MuseumLanPackets {
    interface Verify {
        /** The receiver must validate the manifest digest and durably stage the save before returning. */
        void check(byte[] receivedDoc) throws Exception;
    }
    private static final int MAX_MEMBER=16*1024*1024;
    private static final byte[] EMPTY_HISTORY=("{\"version\":1,\"kind\":\"history\",\"entries\":[],"
            +"\"retired\":[],\"protected\":{},\"resolved\":[],\"contents\":{}}").getBytes(StandardCharsets.UTF_8);
    private static final byte[] COMPLETE="{\"complete\":true}".getBytes(StandardCharsets.UTF_8);
    private static final byte[] INCOMPLETE="{\"complete\":false}".getBytes(StandardCharsets.UTF_8);
    private static final String OK="COMMITTED";
    private final MuseumLanTransport.Session session;
    private final String unit, history, sha1;
    private final long romSize;
    private final byte[] outgoing;
    private final Verify verifier;
    private final Verify oldBackup;
    private final Verify historyCache;
    private final String peerHistoryHash;
    private final String expectedPeerProgress;
    private final byte[] announcedHistory;
    private final byte[] announcedProgress;
    private final Set<String> allowedBackupValues=new HashSet<>();
    private byte[] received;
    private byte[] currentHistory=EMPTY_HISTORY;

    MuseumLanPackets(MuseumLanTransport.Session session,String unit,byte[] outgoing,Verify verifier,
            String peerHistoryHash,Verify historyCache,byte[] localHistory,String expectedPeerProgress,byte[] localProgress,Verify oldBackup) throws Exception {
        this.oldBackup=oldBackup;
        if (unit==null || !unit.matches("save:[0-9a-fA-F]{40}:[1-9][0-9]{0,9}:PROGRESS"))
            throw new IOException("只支持已确认游戏的普通 GBA 存档");
        if (outgoing==null && verifier==null) throw new IOException("缺少接收存档校验");
        check(peerHistoryHash!=null && peerHistoryHash.matches("[a-fA-F0-9]{64}"),"缺少掌机历史摘要");
        check(expectedPeerProgress==null || expectedPeerProgress.matches("[a-fA-F0-9]{64}"),"旧进度摘要无效");
        this.session=session; this.unit=unit; this.outgoing=outgoing; this.verifier=verifier;
        this.historyCache=historyCache; this.peerHistoryHash=peerHistoryHash;
        this.expectedPeerProgress=expectedPeerProgress;
        String[] fields=unit.split(":");
        sha1=fields[1]; romSize=Long.parseLong(fields[2]); history="history:"+sha1+":"+fields[2];
        announcedHistory=localHistory==null ? EMPTY_HISTORY : localHistory;
        MuseumLanHistory.check(announcedHistory,sha1);
        currentHistory=announcedHistory;
        announcedProgress=localProgress;
        if (outgoing!=null) {
            check(Arrays.equals(outgoing,announcedProgress),"发送快照与已确认清单不同");
            noteValue(outgoing);
        }
        else if (announcedProgress!=null) check(isEmptyProgress(announcedProgress),"接收进度与已确认的空快照不同");
    }

    static byte[] run(MuseumLanTransport.Session session,String unitId,boolean selfFirst,byte[] outgoingDoc,
            Verify verifier,String peerHistoryHash,Verify historyCache,byte[] localHistory,String expectedPeerProgress,
            byte[] publishedLocalProgress) throws Exception {
        MuseumLanPackets transfer=new MuseumLanPackets(session,unitId,outgoingDoc,verifier,peerHistoryHash,historyCache,
                localHistory,expectedPeerProgress,publishedLocalProgress,null);
        if (selfFirst) transfer.serve(); else transfer.request();
        return transfer.received;
    }

    private static void check(boolean ok,String detail) throws IOException {
        if (!ok) throw new IOException(detail);
    }
    private static String hash(byte[] doc) throws Exception {
        byte[] digest=MessageDigest.getInstance("SHA-256").digest(doc);
        StringBuilder hex=new StringBuilder(64);
        for (byte b:digest) hex.append(Character.forDigit((b&255)>>>4,16)).append(Character.forDigit(b&15,16));
        return hex.toString();
    }
    private void takeHistory(byte[] doc,boolean initial) throws Exception {
        check(doc!=null,"对端缺少这款游戏的历史备份记录");
        if(initial) check(hash(doc).equalsIgnoreCase(peerHistoryHash),"掌机历史已在计划确认后变化");
        if(Arrays.equals(doc,currentHistory)) return;
        MuseumLanHistory.check(doc,sha1);
        if (initial) {
            check(Arrays.equals(currentHistory,EMPTY_HISTORY) || MuseumLanHistory.containsEarlier(currentHistory,doc,sha1),
                    "掌机历史已删改手机保存过的备份，本次传输已停止");
        } else {
            check(MuseumLanHistory.preserves(currentHistory,doc,sha1,allowedBackupValues),
                    "历史备份有删改或包含其他存档内容，本次传输已停止");
        }
        check(historyCache!=null,"需要能保存本游戏历史备份的接收位置");
        historyCache.check(doc);
        currentHistory=doc;
    }
    private static void noExtraHistory(Packet p) throws IOException {
        check(p.history==null,"收到未列入计划的历史数据");
    }
    private void verifyAndStage(byte[] doc) throws Exception {
        check(doc!=null,"掌机没有可提取的游戏进度");
        noteValue(doc);
        verifier.check(doc);
        received=doc;
    }
    private void noteValue(byte[] doc) throws Exception {
        MuseumFormat.extract(doc,sha1,romSize);
        String hash=new JSONObject(new String(doc,StandardCharsets.UTF_8)).getJSONObject("value").getString("hash");
        allowedBackupValues.add(hash);
    }
    private boolean isEmptyProgress(byte[] raw) throws Exception {
        JSONObject d=new JSONObject(new String(raw,StandardCharsets.UTF_8));
        if (!d.has("value") || !d.isNull("value")) return false;
        JSONObject content=d.getJSONObject("content"), files=content.getJSONObject("files");
        return d.getInt("version")==1 && "save".equals(d.getString("kind")) && d.has("source") &&
            sha1.equalsIgnoreCase(d.getString("sha1")) && romSize==d.getLong("size") && !d.has("profile") &&
            !d.has("content_key") && "PROGRESS".equals(content.getString("unit")) && files.length()==2 &&
            files.has("srm") && files.isNull("srm") && files.has("resume") && files.isNull("resume");
    }
    private void checkOldTarget(byte[] doc) throws Exception {
        if (expectedPeerProgress==null) {
            check(doc==null,"掌机已有进度，请先接收到手机并确认后再发送");
        } else {
            check(doc!=null && hash(doc).equalsIgnoreCase(expectedPeerProgress),"掌机旧进度与已经备份的版本不同，请重新接收");
            if (!isEmptyProgress(doc)) {noteValue(doc); if(oldBackup!=null)oldBackup.check(doc);}
        }
    }
    private void sameAppliedValue(byte[] actual,byte[] chosen) throws Exception {
        check(actual!=null && chosen!=null,"对端未回送已应用的进度");
        byte[] actualBattery=MuseumFormat.extract(actual,sha1,romSize);
        byte[] chosenBattery=MuseumFormat.extract(chosen,sha1,romSize);
        // The exporter can rewrite source/revision after committing. The value hash
        // includes every progress member, including the optional resume.
        String appliedHash=new JSONObject(new String(actual,StandardCharsets.UTF_8)).getJSONObject("value").getString("hash");
        String wantedHash=new JSONObject(new String(chosen,StandardCharsets.UTF_8)).getJSONObject("value").getString("hash");
        check(MessageDigest.isEqual(actualBattery,chosenBattery) && appliedHash.equals(wantedHash),"两端的存档内容不同");
    }

    /** The second device sends requests. An APPLY carries the requester's snapshot, even when it is empty. */
    private void request() throws Exception {
        requestHistory();
        requestProgress();
        requestReconcile();
        requestEnd();
    }
    void requestHistory() throws Exception {
        Packet p=call("READ",history,null); noExtraHistory(p); takeHistory(p.data,true);
        p=call("APPLY",history,announcedHistory); noExtraHistory(p); takeHistory(p.data,false);
        p=call("ACKNOWLEDGE",history,null); requireEmpty(p);
    }
    void requestProgress() throws Exception {
        Packet p;
        Packet current=call("READ",unit,null);
        noExtraHistory(current);
        if (outgoing==null) verifyAndStage(current.data);
        else checkOldTarget(current.data);
        p=call("APPLY",unit,announcedProgress);
        sameAppliedValue(p.data,outgoing==null?received:outgoing);
        takeHistory(p.history,false);
        p=call("ACKNOWLEDGE",unit,null);
        check(p.data==null,"无效的确认回复"); takeHistory(p.history,false);
    }
    void requestReconcile() throws Exception {
        Packet p;
        p=call("HISTORY",history,currentHistory); noExtraHistory(p); takeHistory(p.data,false);
        p=call("ACKNOWLEDGE",history,null); requireEmpty(p);
    }
    void requestEnd() throws Exception {
        Packet p;
        p=call("END","",COMPLETE); requireEmpty(p);
    }

    /** The first device replies. The receiving side never applies a null or unconfirmed snapshot. */
    private void serve() throws Exception {
        serveHistory();
        serveProgress();
        serveReconcile();
        serveEnd();
    }
    void serveHistory() throws Exception {
        Packet p=expect("READ",history); requireEmpty(p); reply(p,announcedHistory,null);
        p=expect("APPLY",history); takeHistory(p.data,true); reply(p,currentHistory,null);
        p=expect("ACKNOWLEDGE",history); requireEmpty(p); reply(p,null,null);
    }
    void serveProgress() throws Exception {
        Packet p;
        p=expect("READ",unit); requireEmpty(p); reply(p,announcedProgress,null);
        p=expect("APPLY",unit);
        if (outgoing==null) verifyAndStage(p.data);
        else checkOldTarget(p.data);
        reply(p,outgoing==null?received:outgoing,currentHistory);
        p=expect("ACKNOWLEDGE",unit); requireEmpty(p); reply(p,null,currentHistory);
    }
    void serveReconcile() throws Exception {
        Packet p;
        p=expect("HISTORY",history); takeHistory(p.data,false); reply(p,currentHistory,null);
        p=expect("ACKNOWLEDGE",history); requireEmpty(p); reply(p,null,null);
    }
    void serveEnd() throws Exception {
        Packet p;
        p=expect("END","");
        boolean complete=Arrays.equals(p.data,COMPLETE);
        check(complete || Arrays.equals(p.data,INCOMPLETE),"结束消息无效");
        // The response acknowledges receipt of END. Its payload records whether
        // the requesting peer actually finished the transaction.
        reply(p,null,null);
        check(complete,"掌机报告本次事务未完成");
    }

    private static void requireEmpty(Packet p) throws IOException {
        check(p.data==null && p.history==null,"确认消息含有额外内容");
    }
    private Packet expect(String op,String id) throws IOException {
        Packet p=read(op,id);
        check(p.status.isEmpty(),"预期收到同步请求");
        noExtraHistory(p);
        return p;
    }
    private Packet call(String op,String id,byte[] data) throws IOException {
        send(new Packet(op,id,"",data,null));
        Packet p=read(op,id);
        if (!OK.equals(p.status)) {
            String detail;
            switch(p.status) {
                case "RECOMPARE": detail="存档或历史在确认后有变动，请重新比较"; break;
                case "BLOCKED": detail="存档正在使用或对端已阻止写入"; break;
                case "PENDING_IDENTITY": detail="掌机尚未识别这款 ROM"; break;
                default: detail="对端未确认本次操作";
            }
            throw new IOException(detail);
        }
        return p;
    }
    private void reply(Packet request,byte[] data,byte[] history) throws IOException {
        send(new Packet(request.op,request.id,OK,data,history));
    }
    private void send(Packet p) throws IOException { session.writeFrame(4,p.encode()); }
    private Packet read(String op,String id) throws IOException {
        Packet p=Packet.decode(session.readFrame(4,MAX_MEMBER*2+65536));
        check(p.op.equals(op) && p.id.equals(id),"对端请求超出本次确认的游戏或操作");
        return p;
    }
    static final class Packet {
        final String op,id,status;
        final byte[] data,history;
        Packet(String op,String id,String status,byte[] data,byte[] history) {
            this.op=op;this.id=id;this.status=status;this.data=data;this.history=history;
        }
        byte[] encode() throws IOException {
            ByteArrayOutputStream raw=new ByteArrayOutputStream();
            DataOutputStream out=new DataOutputStream(raw);
            out.writeInt(1);out.writeUTF(op);out.writeUTF(id);out.writeUTF(status);
            for (byte[] member:new byte[][]{data,history}) {
                check(member==null || member.length<=MAX_MEMBER,"同步内容过大");
                out.writeInt(member==null?-1:member.length);
                if (member!=null) out.write(member);
            }
            return raw.toByteArray();
        }
        static Packet decode(byte[] raw) throws IOException {
            DataInputStream in=new DataInputStream(new ByteArrayInputStream(raw));
            check(in.readInt()==1,"不支持的同步消息版本");
            String op=in.readUTF(), id=in.readUTF(), status=in.readUTF();
            check(op.length()<=16 && id.length()<=100 && status.length()<=32,"无效的同步消息头");
            Packet p=new Packet(op,id,status,member(in),member(in));
            check(in.available()==0,"同步消息包含附加内容");
            return p;
        }
        private static byte[] member(DataInputStream in) throws IOException {
            int n=in.readInt();
            if(n==-1)return null;
            check(n>=0 && n<=MAX_MEMBER && n<=in.available(),"同步数据长度无效");
            byte[] b=new byte[n];in.readFully(b);return b;
        }
    }
}
