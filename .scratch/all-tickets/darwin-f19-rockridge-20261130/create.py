import os
import sys
from pathlib import Path

root = Path(sys.argv[1])
root.mkdir(parents=True, exist_ok=False)
name = os.fsencode(root) + b"/bad\xff.txt"
fd = os.open(name, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
try:
    os.write(fd, b"native-invalid-byte-fixture\n")
finally:
    os.close(fd)
print(repr(os.listdir(os.fsencode(root))))
