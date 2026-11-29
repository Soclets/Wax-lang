// Purpose: making and dropping values on the heap. A tree 10 deep is made and dropped `rounds` times, never read.
static final class Tree {
    final Tree left, right;

    Tree(Tree left, Tree right) {
        this.left = left;
        this.right = right;
    }
}

static Tree build(int depth) {
    if (depth == 0) {
        return new Tree(null, null);
    }
    return new Tree(build(depth - 1), build(depth - 1));
}

static long run(long rounds) {
    long made = 0;
    for (long round = 1; round <= rounds; round++) {
        build(10);
        made = made + 1;
    }
    return made;
}
