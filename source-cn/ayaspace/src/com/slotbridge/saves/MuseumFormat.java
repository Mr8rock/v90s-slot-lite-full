package com.slotbridge.saves;

import org.json.JSONObject;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Base64;
import java.util.Iterator;

/** Reads and verifies the two-member GBA progress document used by Pocket Museum 0.3.6. */
public final class MuseumFormat {
    private MuseumFormat() {}
    public static byte[] extract(byte[] json, String romSha1, long romSize) throws Exception {
        require(json != null && json.length > 0 && json.length <= 32 * 1024 * 1024, "进度文件为空或超过 32 MiB。");
        require(romSha1 != null && romSha1.matches("[0-9A-Fa-f]{40}") && romSize > 0, "缺少 ROM 指纹或大小。");
        JSONObject doc = new JSONObject(new String(json, StandardCharsets.UTF_8));
        require(doc.getInt("version") == 1 && "save".equals(doc.getString("kind")) && !doc.has("profile")
                && !doc.has("content_key"), "请选择受支持的 GBA 存档。");
        require(romSha1.equalsIgnoreCase(doc.getString("sha1")) && romSize == doc.getLong("size"), "存档与所选 ROM 的指纹或大小不同。");
        JSONObject content = doc.getJSONObject("content");
        require("PROGRESS".equals(content.getString("unit")), "请选择普通游戏进度文件。");
        JSONObject files = content.getJSONObject("files");
        require(files.length() == 2 && files.has("srm") && files.has("resume"), "存档缺少完整的进度成员。");
        require(!doc.isNull("source") && !doc.getString("source").trim().isEmpty(), "存档缺少来源设备。");
        JSONObject value = doc.getJSONObject("value");
        JSONObject revision = value.getJSONObject("revision");
        for (Iterator<String> it = revision.keys(); it.hasNext();) {
            String key = it.next();
            require(!key.trim().isEmpty() && revision.getLong(key) > 0, "存档修订信息无效。");
        }
        MessageDigest digest = MessageDigest.getInstance("SHA-256");
        byte[] battery = null;
        for (String key : new String[]{"srm","resume"}) {
            digest.update(key.getBytes(StandardCharsets.UTF_8));
            byte[] data = null;
            if (!files.isNull(key)) {
                Object member = files.get(key);
                require(member instanceof String, "存档数据编码无效。");
                data = Base64.getDecoder().decode((String) member);
            }
            digest.update(ByteBuffer.allocate(8).putLong(data == null ? -1L : data.length).array());
            if (data != null) digest.update(data);
            if ("srm".equals(key)) battery = data;
        }
        byte[] hash = digest.digest();
        StringBuilder hex = new StringBuilder(64);
        for (byte b : hash) hex.append(Character.forDigit((b & 255) >> 4,16)).append(Character.forDigit(b & 15,16));
        require(hex.toString().equals(value.getString("hash")), "存档内容校验失败。");
        require(battery != null && battery.length > 0 && battery.length <= 131072, "没有受支持的 GBA 卡带存档。");
        return battery;
    }
    private static void require(boolean ok,String why) { if (!ok) throw new IllegalArgumentException(why); }
}