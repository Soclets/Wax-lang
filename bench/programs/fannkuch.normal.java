static long run(long size) {
    int n = (int) size;
    int[] perm1 = new int[n];
    int[] count = new int[n];
    for (int i = 0; i < n; i++) {
        perm1[i] = i;
    }
    int maxFlips = 0;
    long checksum = 0;
    long permutations = 0;
    int r = n;
    boolean done = false;
    while (!done) {
        while (r != 1) {
            count[r - 1] = r;
            r = r - 1;
        }
        int[] perm = perm1.clone();
        int flips = 0;
        int k = perm[0];
        while (k != 0) {
            int low = 0;
            int high = k;
            while (low < high) {
                int swap = perm[low];
                perm[low] = perm[high];
                perm[high] = swap;
                low = low + 1;
                high = high - 1;
            }
            flips = flips + 1;
            k = perm[0];
        }
        if (flips > maxFlips) {
            maxFlips = flips;
        }
        if (permutations % 2 == 0) {
            checksum = checksum + flips;
        } else {
            checksum = checksum - flips;
        }
        permutations = permutations + 1;
        boolean rotating = true;
        while (rotating) {
            if (r == n) {
                done = true;
                rotating = false;
            } else {
                int first = perm1[0];
                int i = 0;
                while (i < r) {
                    perm1[i] = perm1[i + 1];
                    i = i + 1;
                }
                perm1[r] = first;
                count[r] = count[r] - 1;
                if (count[r] > 0) {
                    rotating = false;
                } else {
                    r = r + 1;
                }
            }
        }
    }
    return checksum * 100 + maxFlips;
}
