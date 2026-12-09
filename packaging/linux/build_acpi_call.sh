#!/bin/sh
# Build a kernel-compatible acpi_call.ko for the running kernel.
# Tested on CachyOS / kernel 7.3.1 (clang-built kernel).
set -eu

if [ "$(id -u)" -ne 0 ]; then
    echo "run as root: sudo $0" >&2
    exit 1
fi

KVER=$(uname -r)
KDIR="/lib/modules/$KVER/build"

if [ ! -d "$KDIR" ]; then
    echo "kernel headers not found: $KDIR" >&2
    echo "install the headers package for $KVER first" >&2
    exit 1
fi

SRC=$(mktemp -d)
trap 'rm -rf "$SRC"' EXIT

git clone --depth 1 https://github.com/mkottman/acpi_call.git "$SRC/acpi_call"
cd "$SRC/acpi_call"

python3 - "$PWD/acpi_call.c" <<'PY'
import pathlib
import sys

path = pathlib.Path(sys.argv[1])
text = path.read_text()

text = text.replace("#include <asm/uaccess.h>", "#include <linux/uaccess.h>")
text = text.replace("#include <acpi/acpi.h>", "#include <linux/acpi.h>")

old = """static struct file_operations proc_acpi_operations = {
        .owner    = THIS_MODULE,
        .read     = acpi_proc_read,
        .write    = acpi_proc_write,
};"""
new = """static struct proc_ops proc_acpi_operations = {
        .proc_read = acpi_proc_read,
        .proc_write = acpi_proc_write,
};"""

if old in text:
    text = text.replace(old, new)
elif "struct proc_ops" not in text:
    print("warning: acpi_call.c procfs layout not recognized; upstream may have changed", file=sys.stderr)

path.write_text(text)
PY

make -C "$KDIR" M="$PWD" LLVM=1 modules

install -Dm644 "$PWD/acpi_call.ko" /usr/local/lib/openrevo/acpi_call.ko
echo "installed: /usr/local/lib/openrevo/acpi_call.ko"
echo "the openrevo-ec-daemon service will insmod it automatically"
