"""Emit the usage text from a built ARCHIMEDES executable as a Markdown page."""
import argparse
import re
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary")
args = parser.parse_args()
print("# Command reference\n")
print("Generated from the candidate executable. Laboratory guides describe additional domain arguments. [Workstation guide](WORKSTATION.md)\n")
def document(words):
    help_text = subprocess.check_output([args.binary, *words, "--help"], text=True).rstrip()
    print("## " + " ".join(["archimedes", *words]) + "\n")
    print("`" * 3 + "text\n" + help_text + "\n" + "`" * 3 + "\n")
    commands = re.search(r"^Commands:\n((?:  [^\n]+\n?)+)", help_text, re.M)
    if commands:
        for line in commands.group(1).splitlines():
            name = line.strip().split()[0]
            if name != "help":
                document([*words, name])

document([])
