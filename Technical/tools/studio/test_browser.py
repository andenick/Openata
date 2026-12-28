"""Optional offline smoke test. Requires Python Playwright and a local Chromium."""
from pathlib import Path
import shutil
import sys
import tempfile
from playwright.sync_api import sync_playwright
from build import ROOT, catalogue, page


def check(playwright, browser_path, folder, panel=None):
    html = ROOT / 'Outputs/Openata Studio.html'
    assert html.read_text(encoding='utf8') == page(catalogue()), 'Rebuild Studio first'
    browser = playwright.chromium.launch(executable_path=browser_path)
    tab = browser.new_page()
    tab.set_default_timeout(4000)
    errors = []
    tab.on('pageerror', lambda error: errors.append(str(error)))
    tab.route('http://**/*', lambda route: route.abort())
    tab.route('https://**/*', lambda route: route.abort())
    tab.set_content(html.read_text(encoding='utf8'))
    el = tab.locator
    assert not errors, errors
    if panel:
        tab.add_script_tag(content='const local={styles:{Test:[1,0,0,0,0]}}\n' + panel.read_text(encoding='utf8'))
        assert el('#read').is_enabled()
    assert el('#save').is_disabled()
    data = bytes(tab.evaluate('Array.from(file.bytes)'))
    el('#file').set_input_files(dict(name='Grid.mid', mimeType='audio/midi', buffer=data))
    el('#save').wait_for()
    tab.wait_for_function("!document.querySelector('#save').disabled")
    el('#groove summary').click()
    el('#timingOnly').click()
    el('#addDrum').click()
    el('#offset-1-36').fill('10')
    assert '8 moved' in el('#stats').inner_text()
    el('#compare summary').click()
    el('#meterPhase1').fill('1')
    assert 'handoffs' in el('#result1').inner_text()
    el('#step summary').click()
    tab.wait_for_function("document.querySelector('#lanes').children.length===3")
    assert '8 off grid' in el('#lanes').inner_text()

    def save(selector):
        with tab.expect_download() as event:
            el(selector).click()
        out = folder / event.value.suggested_filename
        event.value.save_as(out)
        return out

    el('#expression summary').click()
    assert b'openata-expression' in save('#saveGestures').read_bytes()
    assert '32 hits' in el('#gestures').inner_text()
    el('#swing-1-36').fill('62.5')
    recipe = save('#exportRecipe')
    assert b'openata-meter-comparison' in save('#exportReport').read_bytes()
    assert save('#save').read_bytes() != data
    el('#reset').click()
    assert save('#save').read_bytes() == data
    el('#sideFile').set_input_files(recipe)
    tab.wait_for_function("document.querySelector('#meterPhase1').value==='1'")
    assert '8 moved' in el('#stats').inner_text()
    assert el('#swing-1-36').input_value()=='62.5'
    el('#drumRows input[type=checkbox]').check()
    assert '0 moved' in el('#stats').inner_text()
    el('[data-tab=presets]').click()
    el('#search').fill('analogue')
    el('#destination').select_option('Synth')
    el("article button[aria-pressed]").click()
    el('#favourites').click()
    assert el('#results button').count()==1
    assert b'openata-source-preset' in save('article button:has-text("Save settings")').read_bytes()
    el('[data-tab=rhythms]').click()
    el('#search').fill('Solea')
    el('article button:has-text("Compare")').click()
    assert el('#meterGroups1').input_value()=='3+3+2+2+2'
    for width in [1280,375]:
        tab.set_viewport_size(dict(width=width,height=900))
        assert tab.evaluate('document.documentElement.scrollWidth <= innerWidth'), width
    if panel:
        tab.evaluate("openClip({ticket:'test',name:'Test',notes:[{track:1,pitch:36,beat:0,velocity:80}]})")
        assert el('#addDrum').is_disabled()
        assert el('#create').is_enabled()
        assert el('#save').is_disabled()
    assert not errors, errors
    browser.close()


if __name__ == '__main__':
    with sync_playwright() as p, tempfile.TemporaryDirectory() as out:
        check(p, shutil.which('chromium'), Path(out), Path(sys.argv[1]) if len(sys.argv)>1 else None)
    print('Offline Studio checks passed')
