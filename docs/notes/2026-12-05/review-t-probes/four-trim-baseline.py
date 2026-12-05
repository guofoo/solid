from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
exec((out/'probes/four-trims.py').read_text())

