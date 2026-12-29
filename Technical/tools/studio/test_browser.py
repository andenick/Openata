"""Optional offline smoke test. Requires Python Playwright and a local Chromium."""
from pathlib import Path
import json
import shutil
import sys
import tempfile
from playwright.sync_api import sync_playwright
from build import ROOT, catalogue, page


def check_file_order(tab):
    # Release pending reads in a known order without relying on disk speed.
    result = tab.evaluate("""async () => {
      const original = file.bytes.slice()
      const read = (selector, input) => $(selector).onchange({target:{files:[input]}})
      const slow = () => {
        let resolve, reject
        const wait = new Promise((ok, err) => { resolve=ok; reject=err })
        return {resolve, reject, name:'slow', arrayBuffer:()=>wait, text:()=>wait}
      }
      const fresh = {name:'latest.mid', arrayBuffer:async()=>original}
      const recipe = amount=>JSON.stringify(Study.serialize({...settings(), meters:meters(), amount}))
      const old = slow(), stale = read('#file', old)
      await read('#file', fresh)
      old.resolve(original)
      await stale
      const selected = file.name
      const earlier = slow(), loading = read('#sideFile', earlier)
      await read('#sideFile', {name:'latest.json', text:async()=>recipe(67)})
      earlier.resolve(recipe(34))
      await loading
      const amount = settings().amount
      const failed = slow(), delayed = read('#sideFile', failed)
      await read('#file', fresh)
      failed.reject(Error('obsolete'))
      await delayed
      const notice = $('#notice').textContent
      const reset = slow(), late = read('#sideFile', reset)
      const savingBlocked = $('#save').disabled
      $('#reset').click()
      reset.resolve(recipe(98))
      await late
      return [selected, amount, notice, savingBlocked, settings().amount, $('#save').disabled]
    }""")
    assert result == ['latest.mid', 67, '', True, 0, False], result


def check_inner_voice(tab, save):
    # An inner note changes while the overall peak stays at 80.
    el = tab.locator
    for voices in (4, 6):
        notes = b''.join(bytes([0, 0x90 + ch, 60, 80]) for ch in range(voices))
        ends = b''.join(bytes([0 if ch else 96, 0x80 + ch, 60, 0]) for ch in range(voices))
        track = notes + ends + bytes.fromhex('00 ff 2f 00')
        midi = bytes.fromhex('4d546864 00000006 0000 0001 0060 4d54726b') + len(track).to_bytes(4, 'big') + track
        if voices == 4:
            # Split the first chord into different pitches.
            midi = midi.replace(b'\x91\x3c', b'\x91\x40').replace(b'\x81\x3c', b'\x81\x40')
        name = f'Voices-{voices}.mid'
        el('#file').set_input_files(dict(name=name, mimeType='audio/midi', buffer=midi))
        tab.wait_for_function('name=>file.name===name && pendingRead===null', arg=name)
        el('#reset').click()
        el('#pitch').select_option('64' if voices == 4 else '60')
        el('#accent').press('Home')
        original = el('canvas').evaluate('c=>c.toDataURL()')
        el('#amount').press('End')
        assert el('canvas').evaluate('c=>c.toDataURL()') != original
        summary = el('#voiceReadout').inner_text()
        if voices == 4:
            assert 'Pitch 64' in summary and 'Preview 48' in summary
            assert save('#save').read_bytes() == midi.replace(b'\x91\x40\x50', b'\x91\x40\x30')
        else:
            assert '6 changed' in summary and el('#voiceRows > div').count() == 2
            assert 'Channel 2' in summary and 'Tick 0' in summary
        el('#reset').click()
        assert '0 changed' in el('#voiceReadout').inner_text()
        assert save('#save').read_bytes() == midi


def check(playwright, browser_path, folder, panel=None):
    html = ROOT / 'Outputs/Openata Studio.html'
    assert html.read_text(encoding='utf8') == page(catalogue()), 'Rebuild Studio first'
    browser = playwright.chromium.launch(executable_path=browser_path, args=['--mute-audio'])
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
    assert el('#meterMode').input_value() == 'manual'
    assert el('#cycle').is_enabled()
    assert el('#duration').inner_text() == 'Unknown'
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
    assert el('#bpm').input_value() == '120'
    assert el('#meterMode').input_value() == 'manual'

    # In-track tempo and meter changes at quarter 3, followed by one more quarter.
    events = bytes([0,255,81,3,7,161,32, 0,255,88,4,3,2,24,8,
                    0,144,36,80, 60,128,36,0, 138,100,255,81,3,15,66,64,
                    0,255,88,4,5,3,24,8, 0,144,36,80, 60,128,36,0, 131,36,255,47,0])
    changed = second[:18] + len(events).to_bytes(4,'big') + events
    el('#file').set_input_files(dict(name='Changes.mid', mimeType='audio/midi', buffer=changed))
    tab.wait_for_function("document.querySelector('#source').textContent.includes('Changes.mid')")
    assert el('#duration').inner_text() == '2.5 s'
    assert '3/4 → 5/8' in el('#mapInfo').inner_text()
    assert el('#meterMode').input_value() == 'file'
    assert el('#cycle').is_disabled() and el('#cycle').input_value() == '3'
    assert el('#meterGroups0').input_value() == '3'
    assert el('#measureFollow').is_checked() and el('#measureUnit').is_disabled()
    measured = json.loads(save('#saveMeasure').read_bytes())
    assert [r['beatDenominator'] for r in measured['rows']] == [4,8]
    assert 'changes meter' in el('#layout').inner_text()
    el('#reset').click()
    el('#tempoMode').select_option('manual')
    el('#bpm').fill('90')
    el('#meterMode').select_option('manual')
    el('#cycle').fill('5')
    el('#unit').select_option('8')
    assert el('#duration').inner_text() == '2.667 s'
    assert el('#measureUnit').is_enabled()
    el('#measureFollow').check()
    assert el('#measureUnit').input_value() == '4'
    assert el('#measureUnit').is_disabled()
    el('#measureFollow').uncheck()
    assert el('#measureUnit').input_value() == '8'
    assert 'Manual BPM' in el('#measureGrid').inner_text()
    manual = save('#exportRecipe')
    assert json.loads(manual.read_bytes())['version'] == 3
    assert save('#save').read_bytes() == changed
    el('#reset').click()
    assert el('#duration').inner_text() == '2.5 s' and el('#cycle').input_value() == '3'
    el('#sideFile').set_input_files(manual)
    tab.wait_for_function("document.querySelector('#cycle').value === '5'")
    assert el('#unit').input_value() == '8' and el('#bpm').input_value() == '90'
    el('#tempoMode').select_option('file')
    el('#meterMode').select_option('file')
    assert el('#cycle').input_value() == '3' and el('#duration').inner_text() == '2.5 s'
    assert 'Manual BPM' not in el('#mapInfo').inner_text()
    auto = json.loads(save('#exportRecipe').read_bytes())
    assert auto['settings']['followMeter'] and auto['settings']['manualBpm'] is None
    el('#clock summary').click()
    for width in [375,1280]:
        tab.set_viewport_size(dict(width=width,height=900))
        assert tab.evaluate('document.documentElement.scrollWidth <= innerWidth'), width
    # A pre-map recipe explicitly restores a fixed grid even on a mapped file.
    auto['version'] = 1
    del auto['settings']['followMeter'], auto['settings']['manualBpm']
    el('#sideFile').set_input_files(dict(name='Old.json', mimeType='application/json', buffer=json.dumps(auto).encode()))
    tab.wait_for_function("document.querySelector('#meterMode').value === 'manual'")
    assert 'Older recipes' in el('#pattern').inner_text()
    assert save('#save').read_bytes() == changed
    check_file_order(tab)
    assert save('#save').read_bytes() == changed
    if panel:
        tab.evaluate("openClip({ticket:'test',name:'Test',notes:[{track:1,pitch:36,beat:0,velocity:80}]})")
        assert el('#addDrum').is_disabled()
        assert el('#create').is_enabled()
        assert el('#save').is_disabled()
    assert not errors, errors
    check_inner_voice(tab, save)
    browser.close()


if __name__ == '__main__':
    with sync_playwright() as p, tempfile.TemporaryDirectory() as out:
        check(p, shutil.which('chromium'), Path(out), Path(sys.argv[1]) if len(sys.argv)>1 else None)
    print('Offline Studio checks passed')
