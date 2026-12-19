"""Insert tested listings and the Dudley conversations in the reading copy."""
from pathlib import Path
import re, sys, textwrap
edition = sys.argv[1]
assert edition in ('original','dudley')
dudley = edition == 'dudley'
book = Path('book')
dialogues = {(n,slot):section.strip() for n,slot,section in re.findall(
    r'^## (\d+) (opening|dialogue)\n(.*?)(?=^## \d+ |\Z)',
    (book/'dudley.md').read_text(), re.M | re.S)}
assert len(dialogues)==16
def listing(m):
    file, start, end = m.groups()
    p=Path('examples')/file
    lines=p.read_text().splitlines()
    part=lines[int(start or 1)-1:int(end or len(lines))]
    assert part and (not end or int(end)<=len(lines))
    lang={'.rs':'rust','.lean':'lean','.bazel':'python'}.get(p.suffix,'text')
    return '```'+lang+'\n'+textwrap.dedent('\n'.join(part)).strip()+'\n```'
chapters=[]
for p in sorted(book.glob('0[1-9].md')):
    s=p.read_text()
    for slot in ['opening','dialogue']:
        text=dialogues.get((p.stem,slot),'') if dudley else ''
        if slot=='opening' and p.stem=='01':
            text=((book/'portrait.md').read_text()+'\n'+text if dudley else
                'Rattle accepts a useful part of Rust. It also asks questions that the Rust compiler leaves to you. We will follow one program from a shared Rust file to a statement about a machine execution, stopping to see what each check actually buys us.')
        s=s.replace('{{'+slot+'}}',text)
    s=re.sub(r'\{\{code:([^}:]+)(?::(\d+):(\d+))?\}\}',listing,s)
    assert '{{' not in s and '@RT@' not in s
    chapters.append(s.strip())
assert len(chapters)==9
out=Path('build')/edition
out.mkdir(parents=True,exist_ok=True)
(out/'book.md').write_text('\n\n'.join(chapters)+'\n')
