"""Headless checks for the offline control study. Requires Chromium and Python Playwright."""
import argparse
import csv
from itertools import permutations
from pathlib import Path
import re
import shutil

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent


def source_contract(page):
    """Compare names, preset values and slot order to the current Rust declarations."""
    rust = (ROOT.parent / 'src/lib.rs').read_text()
    effects = re.findall(r'"([^"]+)"', rust.split('const FX:', 1)[1].split('= [', 1)[1].split('];', 1)[0])
    assert page.evaluate('names') == effects
    defaults = page.evaluate('factory(0)')
    for key, pattern in [('wet', '0.32'), ('type', '0, 7'), ('x', '0.28'), ('y', '0.75')]:
        values = re.search(r'\[(' + re.escape(pattern) + r'[^\]]*)\]\[i\]', rust)[1]
        assert [s[key] for s in defaults['slots']] == [float(n) for n in values.split(',')]
    with (ROOT / 'controls.csv').open(encoding='utf-8') as source:
        rows = list(csv.DictReader(source))
    assert len(rows) == 33 and len({r['host_name'] for r in rows}) == 33
    slots = defaults['slots']
    values = [s['wet'] for s in slots] + [defaults['mix'], defaults['output'], 0]
    values.extend(s[key] for s in slots for key in ['type', 'on', 'x', 'y'])
    for i, (row, value) in enumerate(zip(rows, values)):
        assert int(row['id']) == 1000 + 10 * i and int(row['automatable']) == int(i != 8)
        assert int(row['clap_page']) == i // 8 + 1 and int(row['clap_encoder']) == i % 8 + 1
        assert abs(float(row['clap_default']) - value) < 1e-6, row
        assert row['proposed_rack_macro'] == (str(i + 1) if i < 8 else '')

    library = rust.split('const PRESETS:', 1)[1].split('pub static PLUGIN', 1)[0]
    order = list(permutations(range(6)))
    cases = re.findall(r'name: "([^"]+)",.*?values: &\[(.*?)\]', library, re.S)
    assert len(cases) == 6 and defaults['mix'] == 1 and round(defaults['output'] * 42) == 36
    for index, (name, text) in enumerate(cases):
        assert page.evaluate('presets[' + str(index) + ']') == name
        expected = page.evaluate('factory(0)')
        expected['preset'] = index
        for key, value in re.findall(r'\("([^"]+)", ([0-9.]+)\)', text):
            if key == 'order':
                expected['order'] = list(order[int(float(value))])
            else:
                letter, control = key.split('_')
                field = {'effect': 'type', 'mix': 'wet'}.get(control, control)
                expected['slots'][ord(letter)-ord('a')][field] = float(value)
        assert page.evaluate('factory(' + str(index) + ')') == expected, name


def check(page, directory):
    def button(name):
        return page.locator('[data-action="' + name + '"]').first

    def click(name):
        button(name).click()

    def menu(key, n):
        page.locator('[data-menu="' + key + '"]').select_option(str(n))

    def slider(key):
        return page.locator('[data-id="' + key + '"]').first

    def capture(name):
        if directory:
            page.mouse.move(0, 0)
            page.screenshot(path=str(directory / (name + '.png')), full_page=True)

    page.set_default_timeout(2500)
    assert page.locator('.pedal').count() == 6
    source_contract(page)
    assert page.locator('[role=slider]').count() == 20
    capture('Rack')
    page.set_viewport_size({'width': 1160, 'height': 620})
    click('Live')
    assert page.locator('.strip').bounding_box()['height'] == 169
    assert page.evaluate("all('.face').every(f=>f.scrollHeight<=159)")
    capture('Live')
    page.set_viewport_size({'width': 1160, 'height': 820})
    click('Push')
    assert page.locator('.encoders .control').count() == 8
    assert page.locator('.screen').bounding_box()['width'] == 960
    assert page.locator('.screen').bounding_box()['height'] == 160
    capture('Push')
    click('display')
    assert page.locator('.screen').count() == 0
    click('bank4')
    slider('3x').press('End')
    assert slider('3x').get_attribute('aria-valuetext') == 'Bar'
    click('display')
    assert page.locator('.screen .chosen').count() == 1
    capture('Detail')
    click('Rack')
    click('undo')
    assert page.evaluate('state') == page.evaluate('factory(0)')
    page.set_viewport_size({'width': 1160, 'height': 980})
    menu('preset', 2)
    assert page.evaluate('state.slots[2].type===3 && state.slots[3].type===3')
    old = page.evaluate('state.slots')
    handle = page.locator('[data-grip="3"]').bounding_box()
    page.mouse.move(handle['x'] + 10, handle['y'] + 8)
    page.mouse.down()
    page.mouse.move(handle['x'] + 10, handle['y'] - 125, steps=12)
    page.mouse.up()
    assert page.evaluate('state.order') == [0, 1, 3, 2, 4, 5]
    assert page.evaluate('state.slots') == old
    click('undo')
    assert page.evaluate('state.order') == list(range(6))
    click('redo')
    capture('Two-clocks')
    click('Live')
    click('prev2')
    assert page.evaluate('state.order') == list(range(6))
    menu('2', 1)
    assert slider('2x').get_attribute('aria-label') == 'C Cutoff'
    click('toggle2')
    assert not page.evaluate('state.slots[2].on')
    click('Push')
    click('bank0')
    slider('2wet').press('Home')
    slider('2wet').press('Shift+ArrowUp')
    assert page.evaluate('state.slots[2].wet') == .001
    click('bank3')
    assert slider('2wet').get_attribute('aria-valuenow') == '0.1'
    click('toggle2')
    click('Rack')
    assert page.evaluate('state.slots[2].on')
    assert slider('2wet').get_attribute('aria-valuenow') == '0.1'
    point = slider('2wet').bounding_box()
    page.mouse.move(point['x'] + 15, point['y'] + 50)
    page.mouse.down()
    page.mouse.move(point['x'] + 15, point['y'] - 25, steps=12)
    page.mouse.up()
    assert abs(page.evaluate('state.slots[2].wet') - .501) < 1e-5
    click('undo')
    assert page.evaluate('state.slots[2].wet') == .001
    slider('2wet').dblclick()
    assert page.evaluate('state.slots[2].wet') == .23
    click('clock')
    page.locator('#follow').uncheck()
    page.locator('#tempo').fill('95')
    page.locator('#timeForm button').first.click()
    assert '95 BPM · 7/8' in button('clock').inner_text()
    menu('preset', 5)
    assert '95 BPM' in button('clock').inner_text()
    assert page.evaluate('state.order') == [1, 0, 2, 3, 4, 5]
    click('clock')
    page.locator('#follow').check()
    page.locator('#timeForm button').first.click()
    assert '120 BPM' in button('clock').inner_text()
    for n in range(9):
        menu('0',n)
        assert page.locator('.row .art svg').count() == 6
        assert not page.evaluate("$('#body').innerHTML.match(/NaN|undefined|Infinity/)")
    menu('preset',0)
    for w,h in [(320,690), (390,844), (495,796), (530,820), (721,810), (768,840), (1024,768), (1440,1000)]:
        page.set_viewport_size({'width':w,'height':h})
        for view in ['Live','Push','Rack']:
            click(view)
            assert page.evaluate('document.documentElement.scrollWidth <= innerWidth'), (w,view)
            if view=='Rack':
                assert page.evaluate("""all('.pedal').every(p=>{
                 const r = p.getBoundingClientRect();
                 return Array.from(p.querySelectorAll('button,.selector,label,output')).every(e=>{
                  const x=e.getBoundingClientRect();
                  return x.left>=r.left-1 && x.right<=r.right+1 && x.bottom<=r.bottom+1 && x.top>=r.top-1
                 })
                })"""), (w,view)
        if w in (390,768):
            capture('Rack-'+str(w))


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('--captures',type=Path,help='Write the design studies into this directory')
    out = cli.parse_args().captures
    if out:
        out.mkdir(parents=True,exist_ok=True)
    with sync_playwright() as api:
        browser = api.chromium.launch(executable_path=shutil.which('chromium'))
        page = browser.new_page(viewport={'width':1160,'height':980},offline=True)
        errors = []
        page.on('pageerror', lambda err: errors.append(str(err)))
        page.on('request', lambda request: errors.append(request.url))
        page.set_content((ROOT / 'pedalboard.html').read_text(encoding='utf-8'))
        check(page,out)
        assert not errors,errors
        browser.close()
        print('Passed 33 host mappings, preset parity, slot identity, editing, undo, clock and three surfaces at eight widths. No requests or page errors.')
