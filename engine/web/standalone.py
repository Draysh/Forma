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
Path('Moonrise Engine.html').write_text(page)
Path('Moonrise Spring.html').write_text(page.replace('<main aria-label=', '<body data-spring><main aria-label=',1))

Path('Moonrise Keyboard.html').write_text(page.replace('<main aria-label=', '<body data-keyboard><main aria-label=',1))

Path('Moonrise Materials.html').write_text(page.replace('<main aria-label=', '<body data-materials><main aria-label=',1))

Path('Moonrise Controls.html').write_text(page.replace('<main aria-label=', '<body data-controls><main aria-label=',1))

Path('Moonrise Components.html').write_text(page.replace('<main aria-label=', '<body data-components><main aria-label=',1))
Path('Moonrise Library.html').write_text(page.replace('<main aria-label=', '<body data-library><main aria-label=',1))
Path('Moonrise Glass.html').write_text(page.replace('<main aria-label=', '<body data-library data-glass data-classic-library><main aria-label=',1))
Path('Moonrise Liquid.html').write_text(page.replace('<main aria-label=', '<body data-library data-liquid data-classic-library><main aria-label=',1))
Path('Moonrise Volume.html').write_text(page.replace('<main aria-label=', '<body data-volume data-liquid><main aria-label=',1))

Path('Moonrise Focus.html').write_text(page.replace('<main aria-label=', '<body data-focus data-liquid><main aria-label=',1))

Path('Moonrise Quiet Hours.html').write_text(page.replace('<main aria-label=', '<body data-quiet data-liquid><main aria-label=',1))

Path('Moonrise Commands.html').write_text(page.replace('<main aria-label=', '<body data-library="12" data-commands data-liquid><main aria-label=',1))

Path('Moonrise Editorial Library.html').write_text(page.replace('<main aria-label=', '<body data-library data-moonrise-library data-liquid><main aria-label=',1))
Path('Moonrise Couture Library.html').write_text(page.replace('<main aria-label=', '<body data-couture data-library data-moonrise-library data-liquid><main aria-label=',1))
Path('Moonrise Appearance.html').write_text(page.replace('<main aria-label=', '<body data-moonrise data-liquid><main aria-label=',1))

Path('Moonrise Accent.html').write_text(page.replace('<main aria-label=', '<body data-accent data-liquid><main aria-label=',1))

Path('Moonrise Theme.html').write_text(page.replace('<main aria-label=', '<body data-theme data-liquid><main aria-label=',1))

Path('Moonrise Nightfall.html').write_text(page.replace('<main aria-label=', '<body data-nightfall data-liquid><main aria-label=',1))

Path('Moonrise Postcards.html').write_text(page.replace('<main aria-label=', '<body data-postcards data-liquid><main aria-label=',1))

Path('Moonrise Export.html').write_text(page.replace('<main aria-label=', '<body data-cutroom data-mixer data-inspector data-liquid><main aria-label=',1))

Path('Moonrise Clips.html').write_text(page.replace('<main aria-label=', '<body data-cutroom data-clips data-liquid><main aria-label=',1))
Path('Moonrise Mixer.html').write_text(page.replace('<main aria-label=', '<body data-cutroom data-mixer data-liquid><main aria-label=',1))

Path('Moonrise Player.html').write_text(page.replace('<main aria-label=', '<body data-cutroom data-player data-liquid><main aria-label=',1))

Path('Moonrise Cutroom.html').write_text(page.replace('<main aria-label=', '<body data-cutroom data-liquid><main aria-label=',1))

Path('Moonrise Reel.html').write_text(page.replace('<main aria-label=', '<body data-reel data-liquid><main aria-label=',1))

Path('Moonrise System.html').write_text(page.replace('<main aria-label=', '<body data-system data-liquid><main aria-label=',1))

# Keep hosted frames, adapters and WASM in sync across cached upgrades. The
# offline pages above have already inlined their matching host and module.
digest = sha256((site/'forma-sdk.zip').read_bytes())
digest.update((site/'forma.wasm').read_bytes())
version = digest.hexdigest()[:16]
# Inline the same data shipped to offline consumers. Avoid another startup fetch.
tokens = (site/'tokens.json').read_text()
release = tomllib.loads(Path('Cargo.toml').read_text())['package']['version']
for name in ['reference.js', 'reference.css', 'discovery.js', 'index.html', 'website.css', 'website.js', 'lake.js', 'studio.html', 'host.js']:
    asset = site / name
    asset.write_text(asset.read_text().replace('__FORMA_TOKENS__', tokens).replace('__FORMA_BUILD__', version).replace('__FORMA_VERSION__', release))
