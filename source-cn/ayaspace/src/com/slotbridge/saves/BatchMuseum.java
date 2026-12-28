package com.slotbridge.saves;

import java.io.*;
import java.net.InterfaceAddress;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.security.MessageDigest;
import java.util.*;
import org.json.*;

final class BatchMuseum {
    private static final int LIMIT = 16 * 1024 * 1024;
    static final class Reconnect extends IOException {
        Reconnect(String reason) { super(reason); }
    }
    static final class GameIssue extends IOException {
        final int index;
        GameIssue(Pick p,String reason) { super(reason); index=p.index(); }
    }
    record Pick(int index,String sha,long size) {
        String key() { return sha + ":" + size; }
        String progress() { return "save:" + key() + ":PROGRESS"; }
        String history() { return "history:" + key(); }
    }
    static List<Pick> selected(Path stage) throws IOException {
        TreeMap<String,Pick> unique=new TreeMap<>();
        Set<Integer> indices=new HashSet<>();
        for(String line:Files.readAllLines(stage.resolve("selection"),StandardCharsets.UTF_8)){
            String[] parts=line.split(" ");
            if(parts.length!=3 || !parts[1].matches("[0-9a-f]{40}")) throw new IOException("游戏指纹无效");
            Pick p=new Pick(Integer.parseInt(parts[0]),parts[1],Long.parseLong(parts[2]));
            if(p.index()<0 || p.size()<=0 || !indices.add(p.index()) || unique.put(p.key(),p)!=null)
                throw new IOException("勾选的 ROM 重复或无效");
        }
        if(unique.isEmpty()) throw new IOException("请至少勾选一款游戏");
        return List.copyOf(unique.values());
    }
    static void run(Path config,Path stage,InterfaceAddress address) throws Exception {
        List<Pick> picks=null;
        boolean send=false;
        String knownPeer=null, retry=null;
        for(int attempt=0;attempt<3;attempt++){
            try(var l=SlotMuseum.listen(config,address)){
                SlotMuseum.event(retry==null?"ADDRESS":"RECONNECT",l.host+":"+l.port);
                try(var session=l.accept()){
                    if(knownPeer!=null && !knownPeer.equals(session.peerId))throw new IOException("重新连接的设备不同");
                    if(!SlotMuseum.approval("PAIR",session.code))throw new IOException("已取消配对");
                    session.confirm(session.code);
                    knownPeer=session.peerId;
                    ReviewTrace.log("batch_paired attempt="+(attempt+1));
                    if(picks==null){
                        SlotMuseum.event("SELECT","GBA");
                        String mode=SlotMuseum.input.readLine();
                        if(!"SEND".equals(mode) && !"RECEIVE".equals(mode)) throw new IOException("已取消勾选");
                        send="SEND".equals(mode);
                        picks=selected(stage);
                    }
                    transfer(session,stage,config.resolve("archive").resolve(SlotMuseum.peerKey(knownPeer)),picks,send);
                    SlotMuseum.event("DONE",(send?"已同步到 AYASpace ":"本机已接收 ")+picks.size()+" 款游戏的存档");
                    return;
                } catch(Reconnect needed){
                    retry=needed.getMessage();
                    ReviewTrace.log("before_plan_reconnect "+retry);
                }
            } catch(GameIssue problem) {
                SlotMuseum.event("GAME_ERROR",problem.index+" "+problem.getMessage());return;
            }
        }
        throw new IOException("核对仍未完成："+retry+"。请查看 Logs/ayaspace.log");
    }
    static void transfer(MuseumLanTransport.Session s,Path stage,Path dir,List<Pick> picks,boolean send) throws Exception {
        var local=new MuseumLanSync.Inventory(s.selfId);
        var scope=new SlotMuseum.Archive(dir.resolve("scope"));
        var cached=scope.loadExclusions();
        for(String key:cached)local.problems.put(key,"unavailable");
        Map<Pick,MuseumLanSync> games=new LinkedHashMap<>();
        Map<Pick,SlotMuseum.Archive> archives=new HashMap<>();
        Map<Pick,String> knownTags=new HashMap<>();
        for(Pick p:picks){
            var archive=new SlotMuseum.Archive(dir.resolve(p.sha()+"-"+p.size()));
            archives.put(p,archive);
            byte[] battery=send?SlotMuseum.read(stage.resolve(p.index()+".out"),131072):null;
            var g=new MuseumLanSync(p.sha(),p.size(),s.selfId,battery,archive.loadHistory(),archive.loadProgress());
            JSONObject revision=null;
            if(send) {
                byte[] old=archive.load("peer-progress-stamp.json");
                if(old!=null){
                    JSONObject stamp=new JSONObject(new String(old,StandardCharsets.UTF_8));
                    knownTags.put(p,stamp.getString("tag"));
                    if(!stamp.isNull("value"))revision=stamp.getJSONObject("value").getJSONObject("revision");
                }
            }
            local.units.putAll(g.local(null,revision).units);
            games.put(p,g);
        }
        MuseumLanSync.Inventory peer;
        try {
            s.writeFrame(2,local.bytes());
            peer=MuseumLanSync.Inventory.read(s.readFrame(2,LIMIT),s.peerId);
        } catch(java.net.SocketException | EOFException | java.net.SocketTimeoutException lost) {
            throw new Reconnect("选择期间连接已关闭");
        }
        ReviewTrace.log("batch_manifest picks="+picks.size()+" peer_units="+peer.units.size());
        var needed=MuseumLanSync.exclusions(peer,local);
        boolean refresh=!cached.containsAll(needed);
        if(!cached.equals(needed))scope.saveExclusions(needed);
        boolean selfFirst=s.selfId.compareTo(s.peerId)<0;
        Map<String,String> actions=new HashMap<>();
        List<MuseumLanPackets> packets=new ArrayList<>();
        for(Pick p:picks){
            var archive=archives.get(p); var game=games.get(p);
            JSONObject progress=peer.units.get(p.progress()), history=peer.units.get(p.history());
            if(progress==null || history==null || peer.problems.containsKey(p.progress()) || peer.problems.containsKey(p.history()))
                throw new GameIssue(p,"在 AYASpace 中没有匹配的游戏版本或存档记录");
            JSONObject remote=progress.optJSONObject("value");
            if(!send && (remote==null || remote.isNull("content")))throw new GameIssue(p,"尚未在 AYASpace 游戏内保存");
            String tag=progress.getString("tag");
            if(send && remote!=null && !tag.equals(knownTags.get(p))) refresh=true;
            SlotMuseum.write(archive.path.resolve("peer-progress-stamp.json"),progress.toString().getBytes(StandardCharsets.UTF_8));
            String action=(send==selfFirst)?"FIRST":"SECOND";
            if(send && remote!=null && local.units.get(p.progress()).getJSONObject("value").getString("content").equals(remote.optString("content")))
                action="SAME";
            actions.put(p.progress(),action);actions.put(p.history(),"HISTORY");
            // Stage newly received documents. Publish each baseline after Slot imports its matching battery save.
            MuseumLanSync.Archive staged=new MuseumLanSync.Archive(){
                public byte[] loadProgress() throws Exception{return archive.loadProgress();}
                public byte[] loadHistory() throws Exception{return archive.loadHistory();}
                public void saveProgress(byte[] raw) throws Exception{SlotMuseum.write(stage.resolve(p.index()+".doc"),raw);}
                public void saveHistory(byte[] raw) throws Exception{SlotMuseum.write(stage.resolve(p.index()+".history"),raw);}
            };
            packets.add(game.packets(s,progress,history.getString("tag"),raw->SlotMuseum.write(stage.resolve(p.index()+".in"),raw),staged,
                    raw->SlotMuseum.write(archive.path.resolve("before-send-"+tag+".json"),raw)));
        }
        if(refresh){
            try{s.writeFrame(6,new byte[0]);}catch(IOException ignored){}
            throw new Reconnect("已读取对端版本和同步范围");
        }
        byte[] digest=MuseumLanSync.batchPlan(selfFirst?local:peer,selfFirst?peer:local,actions);
        if(!SlotMuseum.approval("PLAN","batch"))throw new IOException("已取消批量计划");
        for(int kind:new int[]{3,5}){
            s.writeFrame(kind,digest);
            if(!MessageDigest.isEqual(digest,s.readFrame(kind,32)))throw new IOException("两端批量计划不一致，未提交存档");
        }
        ReviewTrace.log("batch_committed picks="+picks.size());
        for(var tx:packets){if(selfFirst)tx.serveHistory();else tx.requestHistory();}
        for(var tx:packets){if(selfFirst)tx.serveProgress();else tx.requestProgress();}
        for(var tx:packets){if(selfFirst)tx.serveReconcile();else tx.requestReconcile();}
        var last=packets.get(packets.size()-1);
        for(Pick p:picks){
            var archive=archives.get(p);
            if(!send && !SlotMuseum.approval("APPLY",Integer.toString(p.index())))throw new IOException("RGSP 写入失败");
            archive.saveProgress(send?games.get(p).outgoingDocument():SlotMuseum.read(stage.resolve(p.index()+".doc"),LIMIT));
            Path h=stage.resolve(p.index()+".history");
            if(Files.exists(h))archive.saveHistory(SlotMuseum.read(h,LIMIT));
            ReviewTrace.log("local_applied index="+p.index());
        }
        if(selfFirst)last.serveEnd();else last.requestEnd();
    }
}
