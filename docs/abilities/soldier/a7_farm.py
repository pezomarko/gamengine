"""A7 (2026-12-24): a scratch content folder and a scratch assets root, for looking at clips
under play rows that are not the committed ones (the draft's rows as written; a clip with no
row of its own played through a stance the offline crowd can show). Nothing in the
repository is written: the farm is links to the worktree's files with one real anims.toml.

    python3 -I a7_farm.py ROOT FARM ANIMS.toml      the content folder FARM/content
                                                    (gm-tools content check|build FARM/content)
    python3 -I a7_farm.py ROOT FARM --root BUILT    an assets root FARM/root whose
                                                    assets/built/content is BUILT (the client is
                                                    run with FARM/root as its working folder:
                                                    gm-client `install_root` takes "." first)
"""
import os
import shutil
import sys


def links(src, dst, but):
    os.makedirs(dst, exist_ok=True)
    for name in os.listdir(src):
        if name in but:
            continue
        p = os.path.join(dst, name)
        if os.path.lexists(p):
            os.remove(p) if os.path.islink(p) or os.path.isfile(p) else shutil.rmtree(p)
        os.symlink(os.path.join(src, name), p)


def main():
    root, farm = sys.argv[1], sys.argv[2]
    if sys.argv[3] == '--root':
        built = os.path.abspath(sys.argv[4])
        r = os.path.join(farm, 'root')
        links(os.path.join(root, 'assets'), os.path.join(r, 'assets'), {'built'})
        links(os.path.join(root, 'assets', 'built'), os.path.join(r, 'assets', 'built'), {'content'})
        c = os.path.join(r, 'assets', 'built', 'content')
        if os.path.lexists(c):
            os.remove(c) if os.path.islink(c) else shutil.rmtree(c)
        os.symlink(built, c)
        print('root', r, '-> content', built)
        return
    content = os.path.join(farm, 'content')
    links(os.path.join(root, 'assets', 'content'), content, {'anims.toml'})
    shutil.copyfile(sys.argv[3], os.path.join(content, 'anims.toml'))
    print('content', content)


if __name__ == '__main__':
    main()
