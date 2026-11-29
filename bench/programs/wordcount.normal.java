static long run(long words) {
    java.util.HashMap<String, Long> counts = new java.util.HashMap<>();
    long seed = 42;
    for (long made = 0; made < words; made++) {
        seed = (seed * 1664525 + 1013904223) % 4294967296L;
        String word = "word" + (seed / 65536 % 5000);
        counts.put(word, counts.getOrDefault(word, 0L) + 1);
    }
    long most = 0;
    for (long count : counts.values()) {
        if (count > most) {
            most = count;
        }
    }
    return counts.size() * 1000000L + most;
}
