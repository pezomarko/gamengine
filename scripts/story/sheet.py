import sys
import sheetlib
sys.exit(sheetlib.run(sys.argv[1], force='--force' in sys.argv))
