// Purpose: joining text. One text grows by two characters, `count` times.
static String run(long count) {
    String text = "";
    for (long piece = 1; piece <= count; piece++) {
        text = text + "ab";
    }
    return text;
}
