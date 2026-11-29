// Purpose: shuffling a list in place. A list of 16 whole numbers is reversed `rounds` times, item by item.
static long run(long rounds) {
    int[] items = new int[16];
    for (int i = 0; i < 16; i++) {
        items[i] = i;
    }
    for (long round = 1; round <= rounds; round++) {
        int low = 0;
        int high = 15;
        while (low < high) {
            int swap = items[low];
            items[low] = items[high];
            items[high] = swap;
            low = low + 1;
            high = high - 1;
        }
    }
    return items[0] * 100L + items[15];
}
