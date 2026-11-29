// Ceil: how Java is tuned to build text, a `StringBuilder` growing in place rather than a new string each time.
static String run(long count) {
    StringBuilder text = new StringBuilder();
    for (long number = 0; number < count; number++) {
        text.append(number).append(',');
    }
    return text.toString();
}
