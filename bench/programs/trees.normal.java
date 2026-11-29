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

static long count(Tree tree) {
    if (tree.left == null) {
        return 1;
    }
    return 1 + count(tree.left) + count(tree.right);
}

static long run(long n) {
    int maxDepth = (int) n;
    Tree stretch = build(maxDepth + 1);
    long total = count(stretch);
    Tree longLived = build(maxDepth);
    int depth = 4;
    while (depth <= maxDepth) {
        long rounds = 1;
        for (int doubling = 1; doubling <= maxDepth - depth + 4; doubling++) {
            rounds = rounds * 2;
        }
        long check = 0;
        for (long round = 1; round <= rounds; round++) {
            check = check + count(build(depth));
        }
        total = total + check;
        depth = depth + 2;
    }
    return total + count(longLived);
}
