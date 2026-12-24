"""TripoSR imports `rembg` for its own background removal, whose default model since 2026 is
BRIA's (not free for commercial use). The concept pictures are cut by concept.py before they
come here, so nothing of it is needed: this stub is all the generator sees."""


def remove(*_args, **_kwargs):
    raise RuntimeError("background removal is concept.py's: pass a picture with an alpha channel")


def new_session(*_args, **_kwargs):
    raise RuntimeError("background removal is concept.py's: pass a picture with an alpha channel")
