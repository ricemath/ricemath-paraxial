//! Given public documentation, check introductions, reading links and accessible drawings.

#[cfg(test)]
mod common;
mod tool_present;

use std::process::Command;

#[test]
fn public_functions_connect_plain_introductions_and_reading() {
    let program = r"
from pathlib import Path
import re
import runpy
lint = runpy.run_path('tools/lint/check_fn_docs.py')
count = 0
for path in sorted(Path('src').rglob('*.rs')):
    if 'generated' in path.parts:
        continue
    source = path.read_text()
    code = lint['code_only'](source)
    for match in lint['FUNCTION'].finditer(code):
        raw = source[lint['doc_start'](code, match.start()):match.start()]
        docs = '\n'.join(line.strip()[3:].strip() for line in raw.splitlines()
                         if line.strip().startswith('///'))
        intro = docs.split('\n\n', 1)[0]
        label = f'{path}: {match[1]}'
        assert 'Use ' in intro, f'{label}: introduction must explain when to use it'
        assert re.search(r'^# (?:See also|How it fits)\n', docs, re.M), label
        related = re.split(r'^# (?:See also|How it fits)\n', docs, flags=re.M)[1]
        assert re.search(r'\[`[^`]+`\]', related), f'{label}: missing related function'
        assert re.search(r'^# Further reading\n', docs, re.M), label
        reading = docs.split('# Further reading\n', 1)[1]
        assert re.search(r'\[[^\]]+\]\(https://en.wikipedia.org/wiki/[^\s)]+\)', reading), label
        count += 1
assert count > 0
print(f'{count} public function introductions and reading sections checked')
";
    check(program);
}

#[test]
fn overview_sections_and_accessible_drawings() {
    let program = r"
from pathlib import Path
import re
import runpy
import xml.etree.ElementTree as ET
page = Path('docs/pages/functions.md').read_text()
plain = page.split('## In plain words\n', 1)[1]
opening = plain.strip().split('\n\n', 1)[0]
assert len(re.findall(r'[.!?](?:\s|$)', opening)) <= 2
for label in ('What you can do with it', 'Who uses it', 'Main topics'):
    section = plain.split('### ' + label + '\n', 1)[1].split('\n### ', 1)[0].split('\n## ', 1)[0]
    bullets = re.findall(r'^- (.+)', section, re.M)
    assert bullets, label
    if label == 'Main topics':
        assert all('https://en.wikipedia.org/wiki/' in bullet for bullet in bullets)
assert '## How the parts fit together\n' in page
funcs = runpy.run_path('tools/check_pages.py')['public_functions']()
for name in funcs:
    section = re.split(r'^#{2,3} ' + re.escape(name) + r'(?: [^\n]*)?\n', page, maxsplit=1, flags=re.M)[1].split('\n### ', 1)[0].split('\n## ', 1)[0]
    for label in ('In plain words', 'Inputs', 'Result', 'It fails when', 'Method', 'More detail', 'How it fits'):
        assert '**' + label + ':**' in section, (name, label)
    detail = section.split('**More detail:**', 1)[1].split('\n\n', 1)[0]
    assert 2 <= len(re.findall(r'[.!?](?:\s|$)', detail)) <= 6, name
    related = section.split('**How it fits:**', 1)[1].split('\n\n', 1)[0]
    links = re.findall(r'\]\(#([a-z_0-9]+)\)', related)
    assert any(link in funcs and link != name for link in links), name
images = re.findall(r'!\[([^\]]+)\]\(\.\./images/([^\s)]+\.svg)\)', page)
assert images
for alt, name in images:
    path = Path('docs/images') / name
    assert alt.strip() and path.stat().st_size <= 40 * 1024, name
    root = ET.fromstring(path.read_text())
    assert root.find('{http://www.w3.org/2000/svg}title') is not None, name
    assert root.find('{http://www.w3.org/2000/svg}desc') is not None, name
    for node in root.iter():
        assert node.tag.rsplit('}', 1)[-1].lower() != 'script', name
        for attr, value in node.attrib.items():
            attr = attr.rsplit('}', 1)[-1].lower()
            assert not attr.startswith('on'), (name, attr)
            assert attr != 'href' or value.startswith('#'), (name, value)
print(f'{len(funcs)} function descriptions and {len(images)} accessible drawings checked')
";
    check(program);
}

fn check(program: &str) {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-c", program])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run documentation acceptance check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
