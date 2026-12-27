"""Where things are, counted from this file: the repository's root is two folders up."""
import os

_here = os.path.dirname(os.path.abspath(__file__))        # scripts/story
HERE = _here + '/'
ROOT = os.path.dirname(os.path.dirname(_here)) + '/'      # the repository
STORY = ROOT + 'docs/story/'
CONTENT = STORY + 'content/'
