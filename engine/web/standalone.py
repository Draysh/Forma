"""Embed the exact release module, host and notices for file:// use."""
import html
import tomllib
from hashlib import sha256
from pathlib import Path
from base64 import b64encode
site = Path("site")
wasm = b64encode((site/"forma.wasm").read_bytes()).decode("ascii")
host = (site/"host.js").read_text()
loader = "(await fetch('./forma.wasm?v=__FORMA_BUILD__')).arrayBuffer()"
assert loader in host
host = host.replace(loader, f"Uint8Array.from(atob('{wasm}'), c=>c.charCodeAt(0))")
page = (site/"studio.html").read_text().replace('src="host.js?v=__FORMA_BUILD__">','>\n'+host+'\n')
for name in ['LICENSE', 'THIRD_PARTY.txt']:
    page += '<template><pre>'+html.escape((site/name).read_text())+'</pre></template>'
Path('Forma Engine.html').write_text(page)

Path('Forma Keyboard.html').write_text(page.replace('<main aria-label=', '<body data-keyboard><main aria-label=',1))

Path('Forma Materials.html').write_text(page.replace('<main aria-label=', '<body data-materials><main aria-label=',1))

Path('Forma Controls.html').write_text(page.replace('<main aria-label=', '<body data-controls><main aria-label=',1))

Path('Forma Components.html').write_text(page.replace('<main aria-label=', '<body data-components><main aria-label=',1))
Path('Forma Library.html').write_text(page.replace('<main aria-label=', '<body data-library><main aria-label=',1))
Path('Forma Glass.html').write_text(page.replace('<main aria-label=', '<body data-library data-glass><main aria-label=',1))
Path('Forma Liquid.html').write_text(page.replace('<main aria-label=', '<body data-library data-liquid><main aria-label=',1))
Path('Forma Volume.html').write_text(page.replace('<main aria-label=', '<body data-volume data-liquid><main aria-label=',1))

Path('Forma Focus.html').write_text(page.replace('<main aria-label=', '<body data-focus data-liquid><main aria-label=',1))

Path('Forma Quiet Hours.html').write_text(page.replace('<main aria-label=', '<body data-quiet data-liquid><main aria-label=',1))

Path('Forma Commands.html').write_text(page.replace('<main aria-label=', '<body data-library="12" data-commands data-liquid><main aria-label=',1))

Path('Forma Accent.html').write_text(page.replace('<main aria-label=', '<body data-accent data-liquid><main aria-label=',1))

Path('Forma Theme.html').write_text(page.replace('<main aria-label=', '<body data-theme data-liquid><main aria-label=',1))

Path('Forma Nightfall.html').write_text(page.replace('<main aria-label=', '<body data-nightfall data-liquid><main aria-label=',1))

Path('Forma Postcards.html').write_text(page.replace('<main aria-label=', '<body data-postcards data-liquid><main aria-label=',1))

Path('Forma Export.html').write_text(page.replace('<main aria-label=', '<body data-cutroom data-mixer data-inspector data-liquid><main aria-label=',1))

Path('Forma Clips.html').write_text(page.replace('<main aria-label=', '<body data-cutroom data-clips data-liquid><main aria-label=',1))
Path('Forma Mixer.html').write_text(page.replace('<main aria-label=', '<body data-cutroom data-mixer data-liquid><main aria-label=',1))

Path('Forma Player.html').write_text(page.replace('<main aria-label=', '<body data-cutroom data-player data-liquid><main aria-label=',1))

Path('Forma Cutroom.html').write_text(page.replace('<main aria-label=', '<body data-cutroom data-liquid><main aria-label=',1))

Path('Forma Reel.html').write_text(page.replace('<main aria-label=', '<body data-reel data-liquid><main aria-label=',1))

Path('Forma System.html').write_text(page.replace('<main aria-label=', '<body data-system data-liquid><main aria-label=',1))

# Keep hosted frames, adapters and WASM in sync across cached upgrades. The
# offline pages above have already inlined their matching host and module.
digest = sha256((site/'forma-sdk.zip').read_bytes())
digest.update((site/'forma.wasm').read_bytes())
version = digest.hexdigest()[:16]
release = tomllib.loads(Path('Cargo.toml').read_text())['package']['version']
for name in ['reference.js', 'reference.css', 'discovery.js', 'index.html', 'website.css', 'website.js', 'lake.js', 'studio.html', 'host.js']:
    asset = site / name
    asset.write_text(asset.read_text().replace('__FORMA_BUILD__', version).replace('__FORMA_VERSION__', release))
