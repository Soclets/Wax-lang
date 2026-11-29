// The benchmark driver: checks nothing itself, only runs `run` and prints what it gave and how long it took.
public static void main(String[] arguments) {
    long argument = ARGUMENT;
    int warmups = WARMUPS, runs = RUNS;
    long started = System.nanoTime();
    Object result = run(argument);
    double first = (System.nanoTime() - started) / 1e9;
    for (int index = 0; index < warmups; index++) {
        run(argument);
    }
    StringBuilder times = new StringBuilder();
    for (int index = 0; index < runs; index++) {
        long before = System.nanoTime();
        result = run(argument);
        times.append(index == 0 ? "" : " ").append(String.format(java.util.Locale.ROOT, "%.9f", (System.nanoTime() - before) / 1e9));
    }
    if (result instanceof String text) {
        System.out.println("result text " + text.length() + " " + text.substring(Math.max(0, text.length() - 12)));
    } else {
        System.out.println("result " + result);
    }
    System.out.println("first " + String.format(java.util.Locale.ROOT, "%.9f", first));
    System.out.println("times " + times);
}
