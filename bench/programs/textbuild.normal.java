static String run(long count) {
    String text = "";
    for (long number = 0; number < count; number++) {
        text = text + number + ",";
    }
    return text;
}
