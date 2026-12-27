"""Optional browser regression check. pip install playwright and install Firefox."""
from pathlib import Path
from playwright.sync_api import sync_playwright
with sync_playwright() as pw:
    browser=pw.firefox.launch(headless=True)
    for width in (1280,375):
        p=browser.new_page(viewport={'width':width,'height':980})
        errors=[]
        p.on('pageerror',lambda e: errors.append(str(e)))
        p.goto(Path('index.html').resolve().as_uri())
        assert p.locator('#bars .bar').count()==12
        assert p.locator('#readout tbody tr').count()==12
        assert '23.333' in p.locator('#readout').inner_text()
        assert p.evaluate('document.documentElement.scrollWidth <= window.innerWidth')
        if width==1280:p.screenshot(path='build/preview.png')
        p.select_option('#dataset','held')
        p.select_option('#phase','C2')
        p.select_option('#scale','ratio')
        assert '0.9678' in p.locator('#readout').inner_text()
        p.select_option('#metric','Walk')
        assert p.locator('#readout tbody tr').count()==3
        assert p.evaluate('document.documentElement.scrollWidth <= window.innerWidth')
        assert not errors,errors
        print('Firefox',browser.version,width,'passed')
        p.close()
    browser.close()
