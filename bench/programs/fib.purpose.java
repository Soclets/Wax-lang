// Purpose: calls. A method calls itself `depth` deep, 20,000 times over, and does nothing else.
static long down(long depth) {
    if (depth == 0) {
        return 0;
    }
    return 1 + down(depth - 1);
}

static long run(long depth) {
    long total = 0;
    for (int round = 1; round <= 20000; round++) {
        total = total + down(depth);
    }
    return total;
}
