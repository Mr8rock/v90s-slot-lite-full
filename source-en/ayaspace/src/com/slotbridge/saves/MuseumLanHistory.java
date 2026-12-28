package com.slotbridge.saves;

import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.Base64;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Iterator;
import java.util.Map;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONObject;

/** Read-only validation of Pocket Museum's per-ROM history document. */
final class MuseumLanHistory {
    private static final int LIMIT = 16 * 1024 * 1024;
    private static final int MAX_ENTRIES = 2048;
    private static final Set<String> PURPOSES = new HashSet<>(Arrays.asList(
        "session-start", "progress-replaced", "quick-replaced", "slot1-replaced", "slot2-replaced",
        "slot3-replaced", "slot4-replaced", "quick-prev", "undo"));

    static void check(byte[] archive, String sha1) {
        try { read(archive, sha1); }
        catch (Exception e) { throw new IllegalArgumentException("历史备份无效或此类型暂不支持。", e); }
    }

    // Existing backups remain unchanged. Only a new, verified PROGRESS replacement
    // backup may be added by the native peer as a side effect of applying the save.
    static boolean preserves(byte[] earlier, byte[] later, String sha1) {
        return compare(earlier, later, sha1, false, null);
    }

    static boolean preserves(byte[] earlier, byte[] later, String sha1, Set<String> allowedNewContentHashes) {
        return allowedNewContentHashes != null && compare(earlier, later, sha1, false, allowedNewContentHashes);
    }

    // Between confirmed sessions the phone can create several native backups.
    // Check the whole prior archive before accepting this as the new baseline.
    static boolean containsEarlier(byte[] earlier, byte[] later, String sha1) {
        return compare(earlier, later, sha1, true, null);
    }

    private static boolean compare(byte[] earlier, byte[] later, String sha1, boolean betweenSessions,
                                   Set<String> allowedNewContentHashes) {
        try {
            History old = read(earlier, sha1);
            if (Arrays.equals(earlier, later)) return true;
            History next = read(later, sha1);
            if (!next.retired.entrySet().containsAll(old.retired.entrySet())) return false;
            for (Map.Entry<String, String> entry : old.entries.entrySet()) {
                if (!entry.getValue().equals(next.entries.get(entry.getKey()))) return false;
            }
            if (!next.contents.entrySet().containsAll(old.contents.entrySet())) return false;
            if (betweenSessions) return true;
            if (old.retired.size() != next.retired.size()) return false;
            int added = 0;
            for (String id : next.entries.keySet()) {
                if (old.entries.containsKey(id)) continue;
                String group = id.substring(0, id.lastIndexOf(':'));
                if (++added > 1 || !next.additions.contains(id)
                    || next.sequence.get(id) <= old.latest.getOrDefault(group, 0L)) return false;
                if (allowedNewContentHashes != null && !allowedNewContentHashes.contains(next.entryHashes.get(id))) return false;
            }
            return true;
        } catch (Exception invalid) { return false; }
    }

    private static final class History {
        final Map<String,String> entries = new HashMap<>(), contents = new HashMap<>();
        final Map<String,String> entryHashes = new HashMap<>();
        final Map<String,Long> retired = new HashMap<>();
        final Map<String,Long> latest = new HashMap<>(), sequence = new HashMap<>();
        final Set<String> additions = new HashSet<>();
    }

    private static History read(byte[] archive, String sha1) throws Exception {
        require(archive != null && archive.length > 0 && archive.length <= LIMIT);
        require(sha1 != null && sha1.matches("[a-f0-9]{40}"));
        String text = StandardCharsets.UTF_8.newDecoder().decode(ByteBuffer.wrap(archive)).toString();
        Syntax syntax = new Syntax(text);
        syntax.value(0);
        require(syntax.at == text.length());
        JSONObject doc = new JSONObject(text);
        fields(doc, "version", "kind", "entries", "retired", "protected", "resolved", "contents");
        require(integer(doc, "version") == 1 && string(doc, "kind").equals("history"));
        // Conflict-protected branches have independent retention rules.
        // Leave these archives for Pocket Museum to resolve on the phone.
        require(doc.getJSONObject("protected").length() == 0 && doc.getJSONArray("resolved").length() == 0);
        History history = new History();
        JSONArray retired = doc.getJSONArray("retired"), entries = doc.getJSONArray("entries");
        JSONObject contents = doc.getJSONObject("contents");
        require(retired.length() <= MAX_ENTRIES && entries.length() <= MAX_ENTRIES && contents.length() <= MAX_ENTRIES);
        for (int i = 0; i < retired.length(); i++) {
            JSONObject r = retired.getJSONObject(i);
            fields(r, "sha1", "source", "purpose", "through");
            String group = group(r, sha1);
            long through = integer(r, "through");
            require(through > 0 && history.retired.put(group, through) == null);
        }
        for (Iterator<String> keys = contents.keys(); keys.hasNext();) {
            String hash = keys.next();
            require(hash.matches("[a-f0-9]{64}"));
            JSONObject content = contents.getJSONObject(hash);
            fields(content, "unit", "files");
            String unit = string(content, "unit");
            require(hash.equals(contentHash(content.getJSONObject("files"), unit)));
            history.contents.put(hash, unit);
        }
        Set<String> used = new HashSet<>();
        for (int i = 0; i < entries.length(); i++) {
            JSONObject e = entries.getJSONObject(i);
            if (e.has("written_at")) {
                fields(e, "sha1", "source", "purpose", "sequence", "hash", "written_at");
                require(integer(e, "written_at") >= 0);
            } else fields(e, "sha1", "source", "purpose", "sequence", "hash");
            String g = group(e, sha1), hash = string(e, "hash");
            long seq = integer(e, "sequence");
            require(seq > history.retired.getOrDefault(g, 0L) && history.contents.containsKey(hash));
            String id = g + ":" + seq;
            require(history.entries.put(id, e.toString()) == null);
            history.entryHashes.put(id, hash);
            history.sequence.put(id, seq);
            history.latest.put(g, Math.max(seq, history.latest.getOrDefault(g, 0L)));
            used.add(hash);
            if ("progress-replaced".equals(string(e, "purpose")) && "PROGRESS".equals(history.contents.get(hash))) {
                history.additions.add(id);
            }
        }
        require(used.equals(history.contents.keySet()));
        return history;
    }

    private static String group(JSONObject e, String sha1) throws Exception {
        require(sha1.equals(string(e, "sha1")));
        String source = string(e, "source"), purpose = string(e, "purpose");
        require(!source.trim().isEmpty() && source.length() <= 256 && PURPOSES.contains(purpose));
        return source.length() + ":" + source + ":" + purpose;
    }

    private static String contentHash(JSONObject files, String unit) throws Exception {
        String[] names;
        switch (unit) {
            case "PROGRESS": names = new String[]{"srm", "resume"}; break;
            case "QUICK": names = new String[]{"quick"}; break;
            case "SLOT1": case "SLOT2": case "SLOT3": case "SLOT4":
                names = new String[]{unit.toLowerCase(java.util.Locale.ROOT)}; break;
            default: throw new IllegalArgumentException();
        }
        fields(files, names);
        MessageDigest hash = MessageDigest.getInstance("SHA-256");
        boolean present = false;
        for (String name : names) {
            byte[] raw = null;
            if (!files.isNull(name)) {
                String encoded = string(files, name);
                raw = Base64.getDecoder().decode(encoded);
                require(encoded.equals(Base64.getEncoder().encodeToString(raw)));
                present = true;
            }
            hash.update(name.getBytes(StandardCharsets.UTF_8));
            hash.update(ByteBuffer.allocate(8).putLong(raw == null ? -1L : raw.length).array());
            if (raw != null) hash.update(raw);
        }
        require(present);
        StringBuilder out = new StringBuilder(64);
        for (byte b : hash.digest()) out.append(Character.forDigit((b & 255) >>> 4, 16)).append(Character.forDigit(b & 15, 16));
        return out.toString();
    }

    private static void fields(JSONObject o, String... names) {
        require(o.length() == names.length);
        for (String name : names) require(o.has(name));
    }

    // Native y4.r emits compact JSON. Android's permissive parser alone
    // accepts duplicate fields, trailing data and deeply nested structures.
    private static final class Syntax {
        final String text;
        int at;
        Syntax(String text) { this.text = text; }
        boolean take(char c) {
            if (at == text.length() || text.charAt(at) != c) return false;
            at++;
            return true;
        }
        void quoted(boolean key) {
            require(take('"'));
            while (!take('"')) {
                char c = text.charAt(at++);
                require(c >= ' ');
                if (c != '\\') continue;
                require(!key); // Every supported field name is plain ASCII.
                char escaped = text.charAt(at++);
                if (escaped == 'u') {
                    for (int i = 0; i < 4; i++) require(Character.digit(text.charAt(at++), 16) >= 0);
                } else require("\"\\/bfnrt".indexOf(escaped) >= 0);
            }
        }
        void value(int depth) {
            require(depth <= 10);
            if (take('{')) {
                if (take('}')) return;
                Set<String> seen = new HashSet<>();
                do {
                    int start = at;
                    quoted(true);
                    require(at - start <= 258 && seen.size() < MAX_ENTRIES && seen.add(text.substring(start, at)));
                    require(take(':'));
                    value(depth + 1);
                } while (take(','));
                require(take('}'));
            } else if (take('[')) {
                if (take(']')) return;
                int count = 0;
                do { require(++count <= MAX_ENTRIES); value(depth + 1); } while (take(','));
                require(take(']'));
            } else if (text.charAt(at) == '"') quoted(false);
            else if (text.startsWith("null", at)) at += 4;
            else {
                int start = at;
                if (take('0')) return;
                while (at < text.length() && text.charAt(at) >= '0' && text.charAt(at) <= '9') at++;
                require(at > start && at - start <= 19);
            }
        }
    }
    private static long integer(JSONObject o, String name) throws Exception {
        Object value = o.get(name);
        require(value instanceof Integer || value instanceof Long);
        return ((Number) value).longValue();
    }
    private static String string(JSONObject o, String name) throws Exception {
        Object value = o.get(name);
        require(value instanceof String);
        return (String) value;
    }
    private static void require(boolean valid) { if (!valid) throw new IllegalArgumentException(); }
    private MuseumLanHistory() {}
}
