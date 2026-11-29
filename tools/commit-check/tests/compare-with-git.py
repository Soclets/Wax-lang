# Random messages, checked against git itself: whenever the checker accepts a message, the trailers git reads from it
# (`git interpret-trailers --parse --no-divider`, on the message as written, cut at the scissors line and stripped of
# comment lines, and only stripped, as git commit may store it) hold at most one line naming Claude or Anthropic,
# and that one is an allowed line.
# Usage: python3 -I tests/compare-with-git.py CHECKER NAMES-FILE COUNT SEED
import random
import subprocess
import sys
import tempfile
import os

checker, names_file, count, seed = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
names = [line for line in open(names_file).read().split("\n") if line and not line.startswith("#")]
allowed = {f"Co-Authored-By: {name} <noreply@anthropic.com>" for name in names}

pool = [
    "", "", "", "Some words.", "Body text: with a colon", "Co-Authored-By: Wax Ngin1 Claude <noreply@anthropic.com>",
    "Co-Authored-By: Wax Design Claude <noreply@anthropic.com>", "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
    "co-authored-by: Wax Ngin1 Claude <noreply@anthropic.com>", "Co-Authored-By : Wax Ngin1 Claude <noreply@anthropic.com>",
    "Signed-off-by: A <a@example.invalid>", "(cherry picked from commit 0123456)", "Reviewed-by: B <b@example.invalid>",
    "  continued", "\tcontinued", "# a comment", "# Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>", "---",
    "# ------------------------ >8 ------------------------", "Claude wrote this", "Note: claude", "x\r",
    "Co-Authored-By: Wax Ngin1 Claude <noreply@anthropic.com> ", "Key: value", "not a trailer",
]


def git_trailers(text):
    result = subprocess.run(["git", "interpret-trailers", "--parse", "--no-divider"], input=text.encode(),
                            capture_output=True, check=True)
    return result.stdout.decode().split("\n")


def stripped(text):
    result = subprocess.run(["git", "stripspace", "--strip-comments"], input=text.encode(), capture_output=True,
                            check=True)
    return result.stdout.decode()


def cut(text):
    line = "# ------------------------ >8 ------------------------\n"
    at = 0 if text.startswith(line) else text.find("\n" + line) + 1
    return text if at == 0 and not text.startswith(line) else text[:at]


def bad(trailers):
    suspect = [t for t in trailers if "claude" in t.lower() or "anthropic" in t.lower()]
    return len(suspect) > 1 or any(t not in allowed for t in suspect)


random.seed(seed)
failures = 0
accepted = 0
with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "message")
    for _ in range(count):
        lines = ["subject"] + [random.choice(pool) for _ in range(random.randint(0, 8))]
        text = "\n".join(lines) + random.choice(["\n", ""])
        with open(path, "w") as file:
            file.write(text)
        if subprocess.run([checker, path, names_file], capture_output=True).returncode != 0:
            continue
        accepted += 1
        for version in (text, stripped(cut(text)), stripped(text)):
            if bad(git_trailers(version)):
                failures += 1
                print("FAIL accepted, but git reads a wrong trailer:", repr(text))
                break
print(f"compared with git: {count} messages, {accepted} accepted, {failures} wrongly")
sys.exit(1 if failures else 0)
