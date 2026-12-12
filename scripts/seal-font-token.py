#!/usr/bin/env python3
"""Scrambles the font source's read-only token for the build (CRAFT_FONT_SOURCE_SEALED).

    python3 scripts/seal-font-token.py        # asks for the token without showing it

Prints one hex line. Put it in the GitHub secret CRAFT_FONT_SOURCE_SEALED (Settings > Secrets
and variables > Actions) or in the environment of a local build. It only hides the token from a
glance: anyone with the built program can recover it. Use a fine-grained, read-only token for the
font repository alone, and revoke it if it leaks. The token itself is never stored here.
"""
import getpass

SCRAMBLE = b"craft-apps/font-source/v1"
import sys
# From a pipe (scripts/set-font-token.sh reads it with the shell's own hidden prompt) or, in a bare terminal, typed hidden.
token = (sys.stdin.read() if not sys.stdin.isatty() else getpass.getpass("Read-only token: ")).strip().encode()
if not token:
    raise SystemExit("no token")
print("".join("%02x" % (b ^ SCRAMBLE[i % len(SCRAMBLE)] ^ ((i * 31) & 0xFF)) for i, b in enumerate(token)))
