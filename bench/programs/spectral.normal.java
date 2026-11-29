static double evalA(int i, int j) {
    return 1.0 / ((i + j) * (i + j + 1) / 2 + i + 1);
}

static double[] times(double[] u, int size) {
    double[] out = new double[size];
    for (int i = 0; i < size; i++) {
        double sum = 0.0;
        for (int j = 0; j < size; j++) {
            sum = sum + evalA(i, j) * u[j];
        }
        out[i] = sum;
    }
    return out;
}

static double[] timesTransposed(double[] u, int size) {
    double[] out = new double[size];
    for (int i = 0; i < size; i++) {
        double sum = 0.0;
        for (int j = 0; j < size; j++) {
            sum = sum + evalA(j, i) * u[j];
        }
        out[i] = sum;
    }
    return out;
}

static double run(long n) {
    int size = (int) n;
    double[] u = new double[size];
    for (int i = 0; i < size; i++) {
        u[i] = 1.0;
    }
    double[] v = u;
    for (int round = 0; round < 10; round++) {
        v = timesTransposed(times(u, size), size);
        u = timesTransposed(times(v, size), size);
    }
    double vbv = 0.0, vv = 0.0;
    for (int i = 0; i < size; i++) {
        vbv = vbv + u[i] * v[i];
        vv = vv + v[i] * v[i];
    }
    return Math.sqrt(vbv / vv);
}
