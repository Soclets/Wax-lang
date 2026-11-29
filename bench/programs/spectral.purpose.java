// Purpose: loops over a list of floats. A list of 1,000 floats is summed `rounds` times.
static double run(long rounds) {
    double[] values = new double[1000];
    for (int i = 1; i <= 1000; i++) {
        values[i - 1] = i * 0.5;
    }
    double total = 0.0;
    for (long round = 1; round <= rounds; round++) {
        for (double value : values) {
            total = total + value;
        }
    }
    return total;
}
