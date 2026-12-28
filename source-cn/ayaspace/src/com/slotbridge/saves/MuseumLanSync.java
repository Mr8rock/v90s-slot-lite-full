package com.slotbridge.saves;

import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Base64;
import java.util.Arrays;
import java.util.Iterator;
import java.util.Locale;
import java.util.Map;
import java.util.TreeMap;
import java.util.TreeSet;
import org.json.JSONArray;
import org.json.JSONObject;

/** Pocket Museum 0.3.6 native LAN review and single-ROM progress exchange. */
final class MuseumLanSync {
    interface Confirm { boolean confirm(String title, String detail); }
    interface Sink { void save(byte[] raw) throws Exception; }
    interface Archive {
        default TreeSet<String> loadExclusions() throws Exception { return new TreeSet<>(); }
        default void saveExclusions(TreeSet<String> keys) throws Exception {
            throw new IOException("当前传输端无法保存同步范围索引。");
        }
        byte[] loadHistory() throws Exception;
        byte[] loadProgress() throws Exception;
        void saveHistory(byte[] raw) throws Exception;
        void saveProgress(byte[] raw) throws Exception;
    }
    static final class AlreadyCurrent extends IOException {
        AlreadyCurrent() { super("两端游戏内进度已相同，无需传输。"); }
    }

    static final byte[] EMPTY_HISTORY = utf8("{\"version\":1,\"kind\":\"history\",\"entries\":[],\"retired\":[],\"protected\":{},\"resolved\":[],\"contents\":{}}");
    private static final int MANIFEST = 2;
    private static final int MAX_MANIFEST = 16 * 1024 * 1024;
    private final String sha, progressId, historyId, device;
    private final long size;
    private final byte[] raw, history, baseline;
    private byte[] outgoingDoc;
    private byte[] publishedLocalProgress;

    MuseumLanSync(String sha, long size, String device, byte[] raw, byte[] history, byte[] baseline) throws Exception {
        check(sha != null && sha.matches("[0-9a-fA-F]{40}") && size > 0, "ROM 指纹或大小无效。");
        check(raw == null || (raw.length > 0 && raw.length <= 131072), "请选择不超过 128 KiB 的 GBA 游戏内存档。");
        this.sha = sha.toLowerCase(Locale.ROOT); this.size = size; this.device = device;
        this.raw = raw; this.history = history == null ? EMPTY_HISTORY : history;
        if (baseline != null) MuseumFormat.extract(baseline, this.sha, size);
        this.baseline = baseline;
        String game = this.sha + ":" + size;
        progressId = "save:" + game + ":PROGRESS"; historyId = "history:" + game;
    }

    static byte[] transfer(MuseumLanTransport.Session session, String romSha, long size, byte[] outgoing,
            Confirm confirm, Sink sink, Archive store) throws Exception {
        MuseumLanSync sync = new MuseumLanSync(romSha, size, session.selfId, outgoing, store.loadHistory(), store.loadProgress());
        return sync.exchange(session, confirm, sink, store);
    }

    private byte[] exchange(MuseumLanTransport.Session s, Confirm confirm, Sink sink, Archive store) throws Exception {
        Inventory local = local(null);
        TreeSet<String> cached = store.loadExclusions();
        for (String key : cached) local.problems.put(key, "unavailable");
        Inventory peer;
        if (s.server) {
            s.writeFrame(MANIFEST, local.bytes());
            peer = Inventory.read(s.readFrame(MANIFEST, MAX_MANIFEST), s.peerId);
        } else {
            peer = Inventory.read(s.readFrame(MANIFEST, MAX_MANIFEST), s.peerId);
            for (String key : exclusions(peer, local)) local.problems.put(key, "unavailable");
            s.writeFrame(MANIFEST, local.bytes());
        }
        ReviewTrace.log("single_manifest units=" + peer.units.size() + " problems=" + peer.problems.size()
                + " target_progress=" + peer.units.containsKey(progressId) + " target_history=" + peer.units.containsKey(historyId));
        TreeSet<String> needed = exclusions(peer, local);
        if (!cached.equals(needed)) store.saveExclusions(needed);
        if (!local.problems.keySet().containsAll(needed)) {
            ReviewTrace.log("scope_index_updated exclusions=" + needed.size());
            try { s.writeFrame(6, new byte[0]); } catch (IOException ignored) {}
            throw new IOException("已记住同步范围。请两端返回传输页，重新连接一次。");
        }
        JSONObject remoteProgress = peer.units.get(progressId);
        JSONObject remoteHistory = peer.units.get(historyId);
        check(remoteProgress != null && remoteHistory != null, "掌机未列出此 ROM 的普通进度或历史。请用同一份 ROM 正常保存并退出。");
        check(!peer.problems.containsKey(progressId) && !peer.problems.containsKey(historyId), "对方游戏的存档尚未就绪。");
        String remoteTag = remoteProgress.getString("tag");
        boolean hasOldProgress = !remoteProgress.isNull("value") && !remoteProgress.getJSONObject("value").isNull("content");
        ReviewTrace.log("progress peer_has_save=" + hasOldProgress + " cached_revision=" + (baseline != null));
        if (raw == null) check(hasOldProgress, "掌机中尚无该游戏的普通存档。");
        else if (!remoteProgress.isNull("value")) {
            check(baseline != null && sha256(baseline).equals(remoteTag), "掌机的进度已存在或已改变。请先接收最新进度，再发送。");
            if (Arrays.equals(raw, MuseumFormat.extract(baseline, sha, size))) throw new AlreadyCurrent();
        }
        boolean selfFirst = device.compareTo(s.peerId) < 0;
        String source = ((raw != null) == selfFirst) ? "FIRST" : "SECOND";
        byte[] digest = plan(selfFirst ? local : peer, selfFirst ? peer : local, progressId, historyId, source);
        String detail = raw == null ? "接收掌机的游戏内存档，并在手机保存原始进度。"
                : hasOldProgress ? "用手机所选卡带存档替换掌机的现有进度，并清除该游戏原有的自动继续状态。"
                : "把手机所选卡带存档写入掌机。下次从游戏内读档。";
        check(confirm.confirm(raw == null ? "确认接收存档" : "确认发送存档",
                detail + "\n游戏指纹 " + sha + "\n也请在 AYASpace 核对此计划并确认。"), "已取消本次同步。");
        ReviewTrace.log("waiting_plan_digest");
        s.writeFrame(3, digest);
        check(MessageDigest.isEqual(digest, s.readFrame(3, 32)), "双方确认的同步计划不同，已停止。");
        ReviewTrace.log("matching_plan waiting_commit");
        s.writeFrame(5, digest);
        check(MessageDigest.isEqual(digest, s.readFrame(5, 32)), "对方提交的计划与本机不一致。");
        ReviewTrace.log("commits_match transferring");
        final byte[][] staged = {null};
        MuseumLanPackets.run(s, progressId, selfFirst, outgoingDoc, incoming -> {
            check(sha256(incoming).equals(remoteTag), "掌机存档在确认后已改变。");
            byte[] battery = MuseumFormat.extract(incoming, sha, size);
            JSONObject observed = object(incoming).getJSONObject("value");
            JSONObject promised = remoteProgress.getJSONObject("value");
            check(observed.getString("hash").equals(promised.getString("content"))
                    && equalCounters(observed.getJSONObject("revision"), promised.getJSONObject("revision")),
                    "实际存档版本和掌机确认的清单不符。");
            sink.save(battery);
            store.saveProgress(incoming);
            staged[0] = battery;
        }, remoteHistory.getString("tag"), store::saveHistory, history, raw != null ? remoteTag : null, publishedLocalProgress);
        if (outgoingDoc != null) store.saveProgress(outgoingDoc);
        else check(staged[0] != null, "没有收到已核验的普通存档。");
        return staged[0];
    }

    // The native planner marks one-sided SAVE, PLAY and HISTORY units unavailable.
    // USER units can have a transferable value even on only one side. Exclude
    // them explicitly unless the original per-ROM rule proves they cannot transfer.
    MuseumLanPackets packets(MuseumLanTransport.Session s, JSONObject progress, String historyTag,
            Sink stage, Archive archive, MuseumLanPackets.Verify oldBackup) throws Exception {
        String tag=progress.getString("tag");
        return new MuseumLanPackets(s,progressId,outgoingDoc, incoming -> {
            check(sha256(incoming).equals(tag),"收到的存档与核对清单不符。");
            byte[] battery=MuseumFormat.extract(incoming,sha,size);
            JSONObject got=object(incoming).getJSONObject("value"), wanted=progress.getJSONObject("value");
            check(got.getString("hash").equals(wanted.getString("content")) &&
                    equalCounters(got.getJSONObject("revision"),wanted.getJSONObject("revision")),"存档版本已变更。");
            stage.save(battery);
            archive.saveProgress(incoming);
        },historyTag, archive::saveHistory,history,raw==null?null:tag,publishedLocalProgress,oldBackup);
    }
    byte[] outgoingDocument() { return outgoingDoc; }

    private static boolean userOutsideRom(String id, Inventory local) {
        if (!id.startsWith("user:")) return false;
        try {
            byte[] key = Base64.getUrlDecoder().decode(id.substring(5));
            JSONArray fields = new JSONArray(new String(key, StandardCharsets.UTF_8));
            String type = fields.optString(0), rom = fields.optString(1);
            if (!(type.equals("favorite-rom") || type.equals("override") || type.equals("catalog-toggle") || type.equals("custom-cheat"))) return false;
            String history = "history:" + rom;
            return rom.matches("[0-9a-f]{40}:[0-9]+") && !local.units.containsKey(history) && !local.problems.containsKey(history);
        } catch (Exception invalid) {
            return false;
        }
    }
    static TreeSet<String> exclusions(Inventory peer, Inventory local) throws Exception {
        TreeSet<String> keys = new TreeSet<>();
        for (Map.Entry<String, JSONObject> entry : peer.units.entrySet()) {
            if ("USER".equals(entry.getValue().getString("kind")) && !userOutsideRom(entry.getKey(), local))
                keys.add(entry.getKey());
        }
        return keys;
    }

    Inventory local(Inventory peer) throws Exception { return local(peer,null); }
    Inventory local(Inventory peer, JSONObject knownRevision) throws Exception {
        Inventory local = new Inventory(device);
        JSONObject old = baseline == null ? null : object(baseline).getJSONObject("value").getJSONObject("revision");
        if (knownRevision != null) old=knownRevision;
        JSONObject revision = new JSONObject();
        if (raw != null) {
            TreeMap<String,Long> counts = new TreeMap<>();
            if (old != null) for (Iterator<String> keys = old.keys(); keys.hasNext();) {
                String key = keys.next(); counts.put(key, old.getLong(key));
            }
            long count = counts.containsKey(device) ? counts.get(device) : 0;
            check(count >= 0 && count < Long.MAX_VALUE, "进度版本计数无效。");
            counts.put(device, count + 1);
            for (Map.Entry<String,Long> entry : counts.entrySet()) revision.put(entry.getKey(), entry.getValue());
        }
        JSONObject value = null;
        if (raw != null) {
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            digest.update(utf8("srm")); digest.update(ByteBuffer.allocate(8).putLong(raw.length).array()); digest.update(raw);
            digest.update(utf8("resume")); digest.update(ByteBuffer.allocate(8).putLong(-1L).array());
            value = new JSONObject().put("hash", hex(digest.digest())).put("revision", revision);
        }
        JSONObject files = new JSONObject().put("srm", raw == null ? JSONObject.NULL : Base64.getEncoder().encodeToString(raw))
                .put("resume", JSONObject.NULL);
        JSONObject doc = new JSONObject().put("version", 1).put("kind", "save").put("size", size)
                .put("content", new JSONObject().put("unit", "PROGRESS").put("files", files))
                .put("value", value == null ? JSONObject.NULL : value).put("source", raw == null ? JSONObject.NULL : device).put("sha1", sha);
        byte[] serialized = utf8(doc.toString());
        publishedLocalProgress = serialized;
        outgoingDoc = raw == null ? null : serialized;
        JSONObject stampValue = value == null ? null : new JSONObject().put("content", value.getString("hash")).put("revision", revision);
        local.units.put(progressId, stamp("SAVE", sha256(serialized), stampValue));
        local.units.put(historyId, stamp("HISTORY", sha256(history), null));
        if (peer != null) for (String id : peer.units.keySet()) {
            if (!id.equals(progressId) && !id.equals(historyId)) local.problems.put(id, "unavailable");
        }
        return local;
    }

    static byte[] plan(Inventory first, Inventory second, String progress, String history, String progressSource) throws Exception {
        return batchPlan(first, second, Map.of(progress,progressSource,history,"HISTORY"));
    }
    static byte[] batchPlan(Inventory first, Inventory second, Map<String,String> allowed) throws Exception {
        TreeSet<String> ids = new TreeSet<>(first.units.keySet());
        ids.addAll(second.units.keySet());
        JSONArray units = new JSONArray();
        for (String id : ids) {
            JSONObject left = first.units.get(id), right = second.units.get(id);
            String kind = (left == null ? right : left).getString("kind");
            String action;
            if (allowed.containsKey(id)) {
                check(left != null && right != null && !first.problems.containsKey(id) && !second.problems.containsKey(id),
                        "对端游戏进度或历史不可用。");
                check(kind.equals(right.getString("kind")), "清单成员类型不同。");
                if (!"HISTORY".equals(allowed.get(id))) {
                    check("SAVE".equals(kind), "所选进度的类型无效。");
                    action = allowed.get(id);
                } else {
                    check("HISTORY".equals(kind), "所选历史的类型无效。");
                    action = left.getString("tag").equals(right.getString("tag")) ? "SAME" : "MERGE";
                }
            } else {
                boolean oneSided = (left == null) != (right == null);
                Inventory missing = left == null ? first : second;
                boolean implicit = oneSided && ("SAVE".equals(kind) || "HISTORY".equals(kind) || "PLAY".equals(kind)
                        || ("USER".equals(kind) && userOutsideRom(id, missing)));
                check(implicit || first.problems.containsKey(id) || second.problems.containsKey(id),
                        "计划包含未选择的游戏或设置，已停止。");
                action = "UNAVAILABLE";
            }
            units.put(new JSONObject().put("id", id).put("kind", kind).put("action", action)
                    .put("first", left == null ? JSONObject.NULL : left).put("second", right == null ? JSONObject.NULL : right)
                    .put("selected", JSONObject.NULL));
        }
        JSONObject canonical = new JSONObject().put("first", first.device).put("second", second.device)
                .put("firstProblems", first.problemArray()).put("secondProblems", second.problemArray()).put("units", units);
        return MessageDigest.getInstance("SHA-256").digest(utf8(canonical.toString()));
    }

    static final class Inventory {
        final String device;
        final TreeMap<String,JSONObject> units = new TreeMap<>();
        final TreeMap<String,String> problems = new TreeMap<>();
        Inventory(String device) { this.device = device; }

        static Inventory read(byte[] bytes, String expectedId) throws Exception {
            JSONObject json = object(bytes);
            check(json.getInt("protocol") == 1 && expectedId.equals(json.getString("device")), "掌机清单身份不符。");
            Inventory inventory = new Inventory(expectedId);
            JSONArray entries = json.getJSONArray("units");
            for (int i=0; i<entries.length(); i++) {
                JSONObject entry=entries.getJSONObject(i), raw=entry.getJSONObject("stamp");
                String id=entry.getString("id"), kind=raw.getString("kind"), tag=raw.getString("tag");
                check(id.length() > 0 && tag.matches("[0-9a-f]{64}") && !inventory.units.containsKey(id), "清单成员或摘要无效。");
                JSONObject value = null;
                if (!raw.isNull("value")) {
                    JSONObject original=raw.getJSONObject("value"), rev=original.getJSONObject("revision"), ordered=new JSONObject();
                    TreeSet<String> keys=new TreeSet<>();
                    for (Iterator<String> it=rev.keys(); it.hasNext();) keys.add(it.next());
                    for (String key:keys) ordered.put(key, rev.getLong(key));
                    value=new JSONObject().put("content", original.isNull("content") ? JSONObject.NULL : original.getString("content"))
                            .put("revision", ordered);
                }
                inventory.units.put(id, stamp(kind,tag,value));
            }
            JSONArray errors=json.optJSONArray("problems");
            if (errors!=null) for (int i=0; i<errors.length(); i++) {
                JSONObject entry=errors.getJSONObject(i);
                String id=entry.getString("id"), reason=entry.getString("reason");
                check(!inventory.units.containsKey(id) && !inventory.problems.containsKey(id)
                        && ("blocked".equals(reason) || "unavailable".equals(reason)), "清单问题项无效。");
                inventory.problems.put(id, reason);
            }
            return inventory;
        }

        JSONArray problemArray() throws Exception {
            JSONArray result = new JSONArray();
            for (Map.Entry<String,String> problem:problems.entrySet()) result.put(new JSONObject()
                    .put("id",problem.getKey()).put("reason",problem.getValue()));
            return result;
        }
        byte[] bytes() throws Exception {
            JSONArray list = new JSONArray();
            for (Map.Entry<String,JSONObject> e:units.entrySet()) list.put(new JSONObject().put("id",e.getKey()).put("stamp",e.getValue()));
            // The selected ROM is installed on Slot. Other library items stay out of scope.
            return utf8(new JSONObject().put("protocol",1).put("device",device)
                    .put("orphanSaves",false).put("historyTimes",false)
                    .put("problems",problemArray()).put("units",list).toString());
        }
    }

    private static JSONObject stamp(String kind, String tag, JSONObject value) throws Exception {
        return new JSONObject().put("kind",kind).put("tag",tag).put("value",value==null ? JSONObject.NULL : value);
    }
    private static boolean equalCounters(JSONObject a, JSONObject b) throws Exception {
        if (a.length() != b.length()) return false;
        for (Iterator<String> it=a.keys(); it.hasNext();) {
            String key=it.next();
            if (!b.has(key) || a.getLong(key) != b.getLong(key)) return false;
        }
        return true;
    }
    private static byte[] utf8(String s) { return s.getBytes(StandardCharsets.UTF_8); }
    private static JSONObject object(byte[] data) throws Exception { return new JSONObject(new String(data, StandardCharsets.UTF_8)); }
    private static String sha256(byte[] bytes) throws Exception { return hex(MessageDigest.getInstance("SHA-256").digest(bytes)); }
    static String hex(byte[] bytes) {
        StringBuilder b = new StringBuilder(2*bytes.length);
        for (byte v : bytes) b.append(Character.forDigit((v&255)>>>4,16)).append(Character.forDigit(v&15,16));
        return b.toString();
    }
    private static void check(boolean result, String message) throws IOException { if (!result) throw new IOException(message); }
}
