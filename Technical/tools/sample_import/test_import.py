"""Run from any folder. Optional --browser exercises pickup and download offline."""
import gzip
import json
from pathlib import Path
import re
import shutil
import struct
import subprocess
import unittest
import xml.etree.ElementTree as ET

from build import HERE, PAGE, RACK, frame, page
from tempfile import TemporaryDirectory


def chunk(tag, data):
    return tag + struct.pack('<I', len(data)) + data + (b'\0' if len(data) % 2 else b'')


def fixture():
    # Synthetic decaying noise burst for distinguishing recall from a factory sound.
    n = 173
    audio = bytearray()
    for i in range(12000):
        n = (n * 16807) % 2147483647
        audio.extend(struct.pack('<h', int(((n % 16000) - 8000) * (1 - i / 12000))))
    fmt = chunk(b'fmt ', struct.pack('<HHIIHH', 1, 1, 48000, 96000, 2, 16))
    body = b'WAVE' + fmt + chunk(b'data', audio)
    return chunk(b'RIFF', body + chunk(b'LIST', b'PRIVATE RECORDER')), chunk(b'RIFF', body)


def rack():
    wav, _ = fixture()
    script = """
const Sample = require('./sample.js')
const request = JSON.parse(require('fs').readFileSync(0,'utf8'))
const clean = Sample.clean(Buffer.from(request.wav,'hex'))
Sample.rack(request.frame, clean.wav).then(async b=>process.stdout.write(Buffer.from(await b.arrayBuffer())))
"""
    request = json.dumps(dict(frame=frame(), wav=wav.hex()))
    return subprocess.check_output(['node','-e',script], input=request.encode(), cwd=HERE)


def state(xml):
    return bytes.fromhex(ET.fromstring(xml).findtext('.//ProcessorState'))


def verify(adg):
    original, result = gzip.decompress(RACK.read_bytes()), gzip.decompress(adg)
    _, clean = fixture()
    pattern = rb'<ProcessorState>.*?</ProcessorState>'
    assert re.sub(pattern, b'', result, flags=re.S) == re.sub(pattern, b'', original, flags=re.S)
    raw = state(result)
    assert raw == state(original)[:-1] + b',"embedded_wav":"' + clean.hex().encode() + b'"}'
    assert bytes.fromhex(json.loads(raw)['embedded_wav']) == clean
    assert all(len(line)<=80 for line in ET.fromstring(result).findtext('.//ProcessorState').splitlines())


class Import(unittest.TestCase):
    def test_template_and_state(self):
        verify(rack())

    def test_portable_build(self):
        self.assertEqual(PAGE.read_text(encoding='utf8'), page())


def browser_test():
    from playwright.sync_api import sync_playwright
    with sync_playwright() as p, TemporaryDirectory() as folder:
        browser = p.chromium.launch(executable_path=shutil.which('chromium'))
        tab = browser.new_page(offline=True)
        errors = []
        tab.on('pageerror', lambda e: errors.append(str(e)))
        tab.set_content(PAGE.read_text(encoding='utf8'))
        assert tab.locator('#rack').is_disabled()
        source, _ = fixture()
        tab.locator('#file').set_input_files(dict(name='User take.wav', mimeType='audio/wav', buffer=source))
        tab.locator('#rack:enabled').wait_for()
        assert '48000 Hz' in tab.locator('#duration').inner_text()
        for width in (390, 1280):
            tab.set_viewport_size(dict(width=width,height=880))
            assert tab.evaluate('document.documentElement.scrollWidth <= innerWidth')

        def save(selector):
            with tab.expect_download() as event:
                tab.locator(selector).click()
            path = Path(folder) / event.value.suggested_filename
            event.value.save_as(path)
            return path.read_bytes()

        verify(save('#rack'))
        assert save('#sfz').endswith(b'sample=User take.wav\n')
        tab.locator('#layout').select_option('cues')
        assert tab.locator('#sfz').is_disabled() and tab.locator('#rack').is_enabled()
        tab.locator('#layout').select_option('16')
        slices = save('#sfz').decode().splitlines()
        assert len(slices) == 16 and 'key=36 offset=0 end=749 ' in slices[0]
        assert 'key=51 offset=11250 end=11999 ' in slices[-1]
        verify(save('#rack'))
        # A text drop and an accidental multi-file drop must not clear a slice map.
        tab.evaluate("""() => {
          for (const count of [0, 2]) {
            const transfer = new DataTransfer()
            if (!count) transfer.setData('text/plain', 'not a file')
            for (let i=0; i<count; i++) transfer.items.add(new File([], i+'.wav'))
            document.dispatchEvent(new DragEvent('drop', {dataTransfer:transfer}))
          }
        }""")
        assert tab.locator('#layout').input_value() == '16'
        assert save('#sfz').decode().splitlines() == slices
        verify(save('#rack'))

        # Hold the read until the user cancels or picks a replacement.
        for action in ['cancel', 'replace', 'fail']:
            state = tab.evaluate("""async ([bytes, action]) => {
              const data = Uint8Array.from(bytes)
              let finish, fail
              const wait = new Promise((ok, bad) => { finish=ok; fail=bad })
              const pending = choose([{name:'slow.wav', size:data.length, arrayBuffer:()=>wait}])
              const ready = !el('clear').disabled && el('rack').disabled && el('sfz').disabled
              if (action==='replace') await choose([new File([data], 'recent.wav')])
              else el('clear').click()
              const status = el('status').textContent
              if (action==='fail') fail(Error('Late read failure'))
              else finish(data.buffer)
              await pending
              return [ready, status===el('status').textContent, el('clear').textContent]
            }""", [list(source), action])
            assert state == [True, True, 'Clear']
            if action == 'replace':
                assert tab.locator('#name').inner_text() == 'recent.wav'
                verify(save('#rack'))
            else:
                assert tab.locator('#info').is_hidden()
                assert tab.locator('#rack').is_disabled() and tab.locator('#sfz').is_disabled()
        tab.locator('#file').set_input_files(dict(name='Again.wav', mimeType='audio/wav', buffer=source))
        tab.locator('#rack:enabled').wait_for()
        tab.locator('#clear').click()
        assert tab.locator('#layout').input_value() == 'keys'
        assert tab.locator('#info').is_hidden()
        assert tab.locator('#rack').is_disabled()
        drop = """bytes => {
          const dataTransfer = new DataTransfer()
          dataTransfer.items.add(new File([Uint8Array.from(bytes)], 'drop.wav'))
          document.dispatchEvent(new DragEvent('drop', {dataTransfer}))
        }"""
        tab.evaluate(drop, list(source))
        tab.locator('#rack:enabled').wait_for()
        verify(save('#rack'))
        tab.evaluate(drop, [1,2,3])
        tab.locator('#status.error').wait_for()
        assert tab.locator('#rack').is_disabled() and tab.locator('#sfz').is_disabled()
        assert not errors, errors
        browser.close()
    print('Offline browser import and both downloads passed')


if __name__ == '__main__':
    import sys
    if '--browser' in sys.argv:
        sys.argv.remove('--browser')
        browser_test()
    unittest.main()
