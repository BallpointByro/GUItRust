"""
#########################################
# GUIt - A visual representation of Git #
#########################################

Have YOU ever been interested in programming using powerful sources such as
GitHub? Are you limited by your sheer tech illiteracy? FEAR NO LONGER! Using
GUIt, you can code to your hearts content, and push it all to GitHub without
touching the command line!

Or if you are lazy, like me, this is a much better way to use git.

TO NOTE:
    - Because this version (.py extension) is a Proof Of Concept, not all features will be in this version
        - Watch for the rust version when I finish this POC.
    - Needs `gh auth` to be set up

##########
# BACK.PY
########
# Where the git commands are ran through subprocess
"""

##########
# Modules
########
import subprocess as sp

# Standard push to repo
def push(directory: str, commitMessage: str):
    print(f"TARGET DIRECTORY: {directory}")
    sp.run(["git", "add", "."], cwd=directory, check=True)
    sp.run(["git", "commit", "-m", f"{commitMessage}"], cwd=directory, check=True)
    sp.run(["git", "push", "origin", "main"], cwd=directory, check=True)


# Pulls from main branch
def pull(directory: str):
    try:
        sp.run(["git", "config", "pull.rebase", "false"], cwd=directory, check=True) # May not be needed but there for clarity :3
        sp.run(["git", "pull"], cwd=directory, check=True)
    except sp.CalledProcessError:
        print("Failed to run Git Pull.")
        print("sp.CalledProcessError was raised")
        print("Presumed branch already up to date")

def clone(directory: str, url: str):
    sp.run(["git", "clone", url], cwd=directory, check=True)
