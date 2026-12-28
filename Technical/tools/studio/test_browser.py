"""Optional offline smoke test. Requires Python Playwright and a local Chromium."""
from pathlib import Path
import json
import shutil
import sys
import tempfile
from playwright.sync_api import sync_playwright
from build import ROOT, catalogue, page


def check(playwright, browser_path, folder, panel=None):
    html = ROOT / 'Outputs/Openata Studio.html'
    assert html.read_text(encoding='utf8') == page(catalogue()), 'Rebuild Studio first'
    browser = playwright.chromium.launch(executable_path=browser_path)
    tab = browser.new_page(offline=True)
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
    el('#measure > summary').click()
    assert el('#saveMeasure').is_disabled()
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

    # Measured rows use original timestamps and velocities despite active timing edits.
    tab.wait_for_function("!document.querySelector('#saveMeasure').disabled")
    assert el('#measured summary').count() == 3
    el('#drumRows input[placeholder="Role name"]').fill('Kick')
    el('#measureSource').fill('Test performer')
    capture = json.loads(save('#saveMeasure').read_bytes())
    assert capture['source'] == 'Test performer'
    assert capture['rows'][0]['role'] == 'Kick'
    assert capture['rows'][0]['medianTicks'] == 0
    assert capture['rows'][0]['tempoQuarterBpm'] is None
    original_copy = save('#save').read_bytes()
    el('#measureOrigin').fill('0.025')
    assert '2.5% early' in el('#measured summary').first.inner_text()
    el('#measureUnit').select_option('8')
    el('#measureCells').select_option('3')
    el('#measured summary').first.click()
    el('#measured table').first.wait_for()
    assert '5% early' in el('#measured summary').first.inner_text()
    capture = json.loads(save('#saveMeasure').read_bytes())
    assert capture['grid']['cellTicks'] == 80
    assert abs(capture['rows'][0]['medianTicks'] + 12) < 1e-6
    assert save('#save').read_bytes() == original_copy
    el('#measureOrigin').fill('')
    assert el('#saveMeasure').is_disabled()
    assert el('#measured summary').count() == 0
    assert el('#save').is_enabled()
    el('#copyBeat').click()
    assert el('#measureOrigin').input_value() == '0'
    assert el('#measureUnit').input_value() == '4'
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
    el('#search').fill('Glass Bellows')
    assert 'dBTP' in el('article').inner_text()
    assert 'Ten keys with pressure' in el('article').inner_text()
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
    # Import an independent two-hit fixture with an explicit tempo and known timing.
    events = bytes([0,255,81,3,7,161,32,12,144,39,80,15,128,39,0,
                    129,1,144,39,100,15,128,39,0,0,255,47,0])
    second = b'MThd' + bytes([0,0,0,6,0,0,0,1,1,224]) + b'MTrk' + len(events).to_bytes(4,'big') + events
    el('#file').set_input_files(dict(name='Second.mid', mimeType='audio/midi', buffer=second))
    tab.wait_for_function("document.querySelector('#source').textContent.includes('Second.mid')")
    assert not el('#measureSource').input_value()
    assert 'Kick' not in el('#measured').inner_text()
    summary = json.loads(save('#saveMeasure').read_bytes())
    assert summary['source'] is None
    row = summary['rows'][0]
    assert row['count'] == 2 and row['medianTicks'] == 24 and row['spreadTicks'] == 12
    assert row['velocityContrast'] == 16 and row['tempoQuarterBpm'] == dict(min=120, max=120)
    assert '5% late' in el('#measured summary').first.inner_text()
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
