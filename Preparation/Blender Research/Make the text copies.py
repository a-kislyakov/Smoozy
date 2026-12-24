"""Turns Blender's downloaded HTML manual or Python reference into the plain
text copies `Blender Sources/` holds. Usage: convert.py FROM TO"""
import os, re, shutil, sys
from html.parser import HTMLParser

BLOCKS = {"address","article","aside","blockquote","dd","details","div","dl","dt","figcaption","figure","footer","form",
          "h1","h2","h3","h4","h5","h6","header","hr","li","main","nav","ol","p","pre","section","summary","table","tbody",
          "td","tfoot","th","thead","tr","ul","video"}
SKIP = {"script", "style", "svg"}
VOID = {"img","br","hr","input","meta","link","source","col","wbr","area","track"}

class Page(HTMLParser):
    def __init__(s):
        super().__init__(convert_charrefs=True)
        s.on = 0; s.out = []; s.skip = []; s.seen = False
        s.loose = False   # text since the last block edge
        s.blocks = []
    def text_on_line(s):
        for t in reversed(s.out):
            if t.endswith("\n"): return False
            if t.strip(): return True
            if "\n" in t: return False
        return False
    def handle_starttag(s, tag, attrs):
        a = dict(attrs)
        if tag == "article" and a.get("role") == "main" and not s.seen:
            s.on = 1; s.seen = True; return
        if not s.on: return
        if tag == "article": s.on += 1
        if s.skip:
            if tag not in VOID: s.skip.append(tag)
            return
        if tag in SKIP or (tag == "a" and "headerlink" in (a.get("class") or "")):
            s.skip.append(tag); return
        if tag == "img":
            src = re.sub(r"^(\.\./)+", "", a.get("src") or ""); alt = re.sub(r"^(\.\./)+", "", a.get("alt") or "")
            s.out.append(f"[image: {src}]" if not alt or alt == src else f"[image: {src} - {alt}]")
            s.loose = True
        elif tag == "br": s.out.append("\n")
        elif tag in BLOCKS:
            # A paragraph after loose text gets a blank line, except inside a
            # paragraph Sphinx left open.
            if tag == "p" and s.loose and s.blocks[-1:] != ["p"]: s.out.append("\n\n")
            elif s.text_on_line(): s.out.append("\n")
            s.loose = False
            if tag not in VOID: s.blocks.append(tag)
    def handle_endtag(s, tag):
        if not s.on: return
        if s.skip:
            if tag in s.skip:
                while s.skip.pop() != tag: pass
            return
        if tag == "article":
            s.on -= 1
        if tag in BLOCKS:
            s.out.append("\n\n"); s.loose = False
            if tag in s.blocks:
                while s.blocks.pop() != tag: pass
    def handle_data(s, d):
        if s.on and not s.skip:
            s.out.append(d)
            if d.strip(): s.loose = True

def text(html):
    p = Page(); p.feed(html); p.close()
    t = "".join(p.out).replace("\r", "")
    t = re.sub(r"[^\S\n]+", " ", t)
    t = "\n".join(l.strip() for l in t.split("\n"))
    return re.sub(r"\n{3,}", "\n\n", t).strip("\n") + "\n" if p.seen else None

def main(src, dst):
    n = 0; empty = []
    for root, dirs, files in os.walk(src):
        dirs[:] = [d for d in dirs if d not in ("_static", "_sources", ".doctrees", "_images")]
        for f in files:
            if not f.endswith(".html") or f == "search.html": continue
            rel = os.path.relpath(os.path.join(root, f), src)
            t = text(open(os.path.join(root, f), encoding="utf-8").read())
            if t is None: empty.append(rel); continue
            to = os.path.join(dst, rel[:-5] + ".txt"); os.makedirs(os.path.dirname(to), exist_ok=True)
            open(to, "w", encoding="utf-8").write(t); n += 1
    if os.path.isdir(os.path.join(src, "_images")):
        shutil.copytree(os.path.join(src, "_images"), os.path.join(dst, "_images"), dirs_exist_ok=True)
    print(n, "pages;", "no article:", empty)

if __name__ == "__main__": main(*sys.argv[1:3])
