// Purpose: a map with text keys. 1,000 keys are made once, then each is looked up and counted `rounds` times.
static long run(long rounds) {
    String[] keys = new String[1000];
    java.util.HashMap<String, Long> counts = new java.util.HashMap<>();
    for (int i = 1; i <= 1000; i++) {
        keys[i - 1] = "key" + i;
        counts.put("key" + i, 0L);
    }
    for (long round = 1; round <= rounds; round++) {
        for (String key : keys) {
            counts.put(key, counts.getOrDefault(key, 0L) + 1);
        }
    }
    return counts.get("key500") * 1000 + counts.size();
}
