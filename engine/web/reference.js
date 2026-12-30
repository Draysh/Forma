// Explanations stay specific to each example. The calls and argument values
// come from the same checked Rust recipes as the desktop studio.
const purpose = {
  'Segmented control': 'Choose one response from a short list and see the selection move.',
  'Filter chips': 'Combine independent filters to narrow a collection.',
  'Aspect ratio': 'Compare frame shapes before choosing a crop.',
  'Rating': 'Set a score from one to five stars.',
  'Radio cards': 'Give mutually exclusive choices enough space for a name and a description.',
  'Switch & checkbox': 'Turn a setting on immediately or mark an option for inclusion.',
  'Button & icon button': 'Pair a primary action with a compact favourite toggle.',
  'Reactions': 'Add or remove a reaction and watch the count follow the press.',
  'Confirm button': 'Ask for a second press before committing an action.',
  'Status button': 'Keep the action, its progress and the result in one place.',
  'Toggle group': 'Combine formatting choices without opening a menu.',
  'Split button': 'Run the default action or pick another export format.',
  'Text field': 'Edit a preset name with a visible character budget.',
  'Number field': 'Type a precise frame count or nudge it one frame at a time.',
  'Tag input': 'Turn short labels into removable tags as you type.',
  'One-time code': 'Enter six digits in one field with a separate space for each digit.',
  'Search & select': 'Filter a list of cities as you type and choose a result.',
  'Seed field': 'Recreate a pattern from a number or shuffle to find a new one.',
  'Slider': 'Set a value within a range by dragging the handle or choosing a point on the track.',
  'Step slider': 'Snap to one of seven positions without landing between stops.',
  'Ratio slider': 'Divide a total between two values. Moving one adjusts the other.',
  'Gradient slider': 'Choose a tint by sampling a continuous colour ramp.',
  'Histogram slider': 'Select a single bin on the smooth Silk histogram.',
  'Ruler': 'Use the tick marks to set a distance in pixels.',
  'Calendar': 'Choose a single day and step between months.',
  'Date range': 'Pick a start day, then an end day in the same month.',
  'Color palette': 'Choose a named swatch to change the accent across Moonrise.',
  'Time picker': 'Set hours and minutes independently or jump twelve hours with the sky control.',
  'Tabs': 'Switch between related views while keeping their place in the navigation.',
  'Breadcrumbs': 'Return to a parent location without retracing every step.',
  'Pagination': 'Move through a long collection one page at a time.',
  'Step indicator': 'Show progress through a sequence and let people revisit a stage.',
  'Document tabs': 'Switch files or close one without disturbing the rest of the workspace.',
  'Toolbar': 'Keep frequently used tools in reach and show which ones are active.',
  'Dialog': 'Ask for a decision before the current task can continue.',
  'Bottom sheet': 'Bring a short set of options up from the bottom of the view.',
  'Confirm popover': 'Confirm a removal beside its trigger without leaving the list.',
  'Tooltip': 'Explain a control on hover or focus. Tap to keep the hint visible.',
  'Hover card': 'Reveal a person’s details without leaving the conversation.',
  'Account menu': 'Switch accounts without losing context.',
  'Undo toast': 'Give someone a brief chance to reverse an action.',
  'Alert banner': 'Keep an update visible until the reader dismisses it.',
  'Progress & meter': 'Compare the same progress value on a bar and a ring.',
  'Spinner & skeleton': 'Keep the preset name visible as loading changes to a confirmation.',
  'Checklist': 'Track several independent tasks and show how many remain.',
  'Empty state': 'Help someone create the first item in a collection.',
  'Sortable table': 'Sort by a column and reverse the order with a second press.',
  'File tree': 'Explore nested folders without losing the expanded branches.',
  'Accordion': 'Reveal a section of details while keeping the other headings in view.',
  'Timeline': 'Mark the current milestone in a sequence of events.',
  'Reorderable list': 'Move items through a list with an action on each row.',
  'Filter bar': 'Show one subset of a collection at a time.',
  'Line & bar': 'Compare a trend with the individual values that shape it.',
  'Scatter & bubble': 'Compare sample positions, then use size to reveal a second measurement.',
  'Heatmap & dots': 'Read the same intensity pattern as a grid of cells or points.',
  'Radar & rings': 'Compare several measurements around a shared centre.',
  'Funnel & split bar': 'Compare a sequence of stages with each stage’s share of the total.',
  'Candles & histogram': 'Compare session changes with the number of closes in each ten-point interval.',
  'Week strip': 'Pick a day from a single week without opening a calendar.',
  'Kanban': 'Move a task between stages while keeping its destination clear.',
  'Gantt chart': 'Shift a project’s start date and see the schedule move with it.',
  'Schedule picker': 'Choose the days of the week when a routine should repeat.',
  'Task list': 'Check off project work and keep the remaining items in view.',
  'Countdown': 'Start a short timer and track its remaining time.',
  'Chat': 'Compose and send a message in a local sample conversation.',
  'Comments': 'Draft a reply and add it to a sample thread.',
  'Presence': 'Adjust the group size and see how a compact row represents each member.',
  'Carousel': 'Browse a sequence of slides with previous and next actions.',
  'Now playing': 'Trace playback across an audio waveform in a silent preview.',
  'Image comparison': 'Slide the boundary across a scene to compare two treatments.',
  'Rolling number': 'Watch a value roll towards its new total after each addition.',
  'Loaders': 'Reveal a waveform as the audio preview becomes ready.',
  'Dock': 'Choose a destination from a row of responsive icons.',
  'Control tiles': 'Switch a feature on or off using the entire tile.',
  'Keycaps': 'Press and release a key to feel its spring return.',
  'Spring motion': 'Replay a spring and compare how quickly it comes to rest.',
  'Reasoning': 'Let readers reveal the steps behind a sample answer.',
  'Tool calls': 'Inspect the operation and result of a sample tool call.',
  'Sources': 'Expand references without interrupting the answer.',
  'Model picker': 'Choose a model size from a compact set of options.',
  'Suggestions': 'Start with a suggested prompt instead of an empty field.',
  'Context meter': 'Compare the space used by a conversation with the available capacity.',
  'Code block': 'Present a short snippet with a dedicated copy action.',
  'Log console': 'Reveal build output when someone needs to inspect it.',
  'Pipeline': 'Simulate a build moving through its stages.',
  'Feature flags': 'Enable features independently and see each setting at a glance.',
  'Coverage': 'Compare overall test coverage with individual reports.',
  'Uptime': 'Inspect a service’s recent availability across different time spans.',
  'Dot matrix': 'Show a series of sample heights as columns of lights.',
  'Radial gauge': 'Read a value along a partial circle.',
  'Level meter': 'Show the active share of a scale with a row of segments.',
  'Event track': 'Emphasize peaks without changing the order of the samples.',
  'Readout': 'Tune a frequency in small increments with the value always visible.',
  'Waveform': 'Sweep a marker across a series of sample heights.',
  'Typography': 'Compare Moonrise’s display and body lettering on the same text.',
  'Icons': 'Cycle through icon families and inspect their silhouettes at two sizes.',
  'Status badges': 'Pair a short state label with colour so the meaning is visible either way.',
  'Avatar stack': 'Show several contributors in a small space using overlapping initials.',
  'Metric card': 'Read a headline number alongside its recent trend.',
  'Expandable card': 'Keep the summary visible as a reader opens the details.',
}

// Values shown here are the arguments passed in the Rust snippet, in order.
// Keep names separate so labels cannot leak into copied code.
const parameters = {
  preset_loader: 'p id r name state',
  tree_branch: 'p id r label open', action_popover: 'p id r trigger action open',
  couture_modes: 'p first r labels chosen', couture_intensity: 'p id r label value', couture_text: 'r text ink',
  moonrise_spinner: 'r phase t', moonrise_wave_preview: 'r samples progress reduced t',
  moonrise_plot: 'r kind values t', moonrise_progress_ring: 'r value width t',
  segments_with_icons: 'p first r labels icons selected', choice: 'p id r label on style',
  aspect_ratios: 'p first r ratios selected', rating: 'p first r value', choices: 'p first r labels selected style',
  toggle: 'p id r label on', action_button: 'p id r item primary selected', keycap: 'p id r label primary release',
  button: 'p id r label', spinner: 'r phase t', text_input: 'p id r prompt field count', code_input: 'p id r label field',
  precise_slider: 'p id r label range value', scale_slider: 'p id r label track value',
  calendar: 'p first r month selection', swatches: 'p first r colors selected', time_picker: 'p first r label time',
  pager: 'p first r label display', steps: 'p first r labels active', document_tab: 'p id r name selected',
  toolbar: 'p first r items selected', dialog: 'p first r title detail confirm', disclosure: 'p id r label open',
  badge: 'r text color t', avatar: 'x y radius initials t', progress: 'r amount t', progress_ring: 'r value width t',
  skeleton: 'r rows phase t', checklist: 'p first r labels checked', table: 'p first r headers rows sort',
  timeline: 'r items current t', reorder_list: 'p first r items', plot: 'r kind values t',
  weekdays: 'p first r first_day selected', animate: 'id channel goal s', stepper: 'p first r label display',
  waveform: 'r samples progress t', key_row: 'p first r labels style', segments: 'p first r labels selected',
  round: 'r radius c', arc: 'r start turns width color', text: 'text x y size style c', glyph: 'glyph x y size ink',
}

const adjust = ['Slider', 'Step slider', 'Ratio slider', 'Gradient slider', 'Histogram slider', 'Ruler',
  'Image comparison', 'Progress & meter', 'Context meter', 'Radial gauge', 'Level meter']
const editors = ['Text field', 'Number field', 'Tag input', 'One-time code', 'Search & select', 'Seed field', 'Chat', 'Comments']
const dismiss = ['Dialog', 'Bottom sheet', 'Tooltip', 'Hover card', 'Split button', 'Confirm popover', 'Account menu']

// Explain the inputs the caller supplies instead of repeating "p = p".
const inputs = {
  p: 'Canvas to paint on',
  r: 'Bounds in logical pixels',
  id: 'Stable control ID',
  first: 'First ID in a consecutive range',
  field: 'Text and selection retained between frames',
}

function shortcuts(title) {
  const keys = [['Tab', 'Move focus']]
  if (adjust.includes(title)) return [...keys, ['← →', 'Adjust by one step'], ['Home End', 'Jump to either limit']]
  if (title === 'Time picker') return [...keys, ['↑ ↓', 'Adjust the selected time field'], ['0–9', 'Type a value']]
  if (editors.includes(title)) {
    if (title === 'Number field') keys.push(['↑ ↓', 'Step by one frame'])
    if (['Tag input', 'Chat', 'Comments'].includes(title)) keys.push(['Enter', title === 'Tag input' ? 'Add the tag' : 'Post the message'])
    else keys.push(['Enter', 'Finish editing'])
    if (title === 'Search & select') keys.push(['Space', 'Choose the focused result'])
    return keys
  }
  keys.push(['Space Enter', 'Activate a control'])
  if (dismiss.includes(title)) keys.push(['Esc', 'Dismiss the overlay'])
  return keys
}

export function referenceInfo(item) {
  const names = parameters[item.method]?.split(' ')
  const title = item.title.replace(/^Pixel (icons|loaders)$/, (_, word) => word[0].toUpperCase()+word.slice(1))
  if (!purpose[title] || names?.length !== item.args.length)
    throw new Error('Missing component reference for ' + item.title)
  return {
    purpose: purpose[title],
    args: names.map((name, i) => {
      const value = item.args[i]
      const input = value === name || (name === 'first' && value === 'id')
      return {name, value, description: input && inputs[name]}
    }),
    keys: shortcuts(item.title),
    live: ['precise_slider', 'couture_intensity', 'scale_slider'].includes(item.method),
  }
}

// A slider is the last argument in each checked slider example. Keep the
// exact whitespace of the short call and the multi-line Rust variant.
function withValue(item, value) {
  const literal = String(Math.round(value)) + (item.method === 'scale_slider' ? '' : '.')
  const source = item.code.replace(/\b\d+\.?((?:,?\s*)\);\s*\}\s*)$/, literal + '$1')
  return {literal, source}
}

async function downloadPreview(frames, slug, toast) {
  try {
    const samples = frames.map(frame => {
      const doc = frame.contentDocument
      if (doc?.querySelector('#status')?.textContent === '') return doc.querySelector('canvas')
    })
    if (!samples.every(c => c?.width && c.height)) return toast('Wait for the preview to load')
    const result = document.createElement('canvas')
    result.width = samples.reduce((w, c) => w + c.width, 0)
    result.height = Math.max(...samples.map(c => c.height))
    const context = result.getContext('2d')
    let x = 0
    for (const canvas of samples) {
      context.drawImage(canvas, x, 0)
      x += canvas.width
    }
    const blob = await new Promise(resolve => result.toBlob(resolve, 'image/png'))
    const link = document.createElement('a')
    link.href = URL.createObjectURL(blob)
    link.download = 'moonrise-' + slug + '.png'
    link.click()
    setTimeout(() => URL.revokeObjectURL(link.href), 30000)
  } catch {
    toast('Could not save this preview')
  }
}

export function mountReference(root, {item, groups, url, code, escape, toast, icon, post, themeFor, showIcons}) {
  const doc = referenceInfo(item)
  const group = groups[item.section]
  const related = group.items.filter(it => it.i !== item.i)
    .sort((a, b) => Math.abs(a.i - item.i) - Math.abs(b.i - item.i)).slice(0, 3)
  const find = selector => root.querySelector(selector)
  const action = (name, description, body) =>
    `<button data-action="${name}" title="${description}" aria-label="${description}">${body}</button>`
  root.innerHTML = `
    ${showIcons ? '' : `<p class="ref-lead">${escape(doc.purpose)}</p>`}
    <section class="ref-lab" aria-label="Interactive preview">
      <div class="ref-tools">
        <label>${icon('Maximize')}<select aria-label="Preview width">
          <option value="">Fit width</option>
          <option value="320">320 px</option>
          <option value="390">390 px</option>
          <option value="560">560 px</option>
        </select>${icon('Down')}</label>
        ${action('compare', 'Compare light and dark', icon('Sun') + '<span>Compare</span>')}
        ${action('reset', 'Reset preview', icon('Reset'))}
        ${action('png', 'Download preview as PNG', icon('Download') + '<span>PNG</span>')}
      </div>
      <div class="ref-stage"></div>
      <p class="ref-compare" hidden>Try each theme independently.${doc.live ? ' The first preview controls the code.' : ''}</p>
    </section>
    <div class="ref-heading"><h2>Rust example</h2><span>${doc.live ? 'Live value' : 'Example values'}</span></div>
    <p class="ref-note">${escape(item.note)}</p>
    ${code(item.code)}
    <div class="ref-details">
      <section>
        <h3>Arguments</h3>
        <code>${escape(item.owner + '::' + item.method)}</code>
        <dl>${doc.args.map(({name, value, description}) =>
          `<div><dt><code>${name}</code></dt><dd>${description || '<code>' + escape(value) + '</code>'}</dd></div>`).join('')}</dl>
      </section>
      <section>
        <h3>Keyboard</h3>
        <dl>${doc.keys.map(([keys, text]) =>
          `<div><dt>${keys.split(' ').map(key => '<kbd>' + key + '</kbd>').join(' ')}</dt><dd>${text}</dd></div>`).join('')}</dl>
      </section>
    </div>
    <div class="ref-heading"><h2>Related</h2><a href="#/components/${group.slug}">All ${escape(group.title)} ${icon('arrow')}</a></div>
    <div class="ref-related">${related.map(it =>
      `<a href="${it.path}">${escape(it.title)} ${icon('arrow')}</a>`).join('')}</div>
  `

  const stage = find('.ref-stage')
  const compare = find('[data-action=compare]')
  const width = find('.ref-tools select')
  const query = 'library=' + item.section + '&tile=' + item.i
  const height = item.section === 4 ? 274 : item.section === 6 ? 238 : 204
  let primary, secondary
  function newFrame(other = false) {
    const frame = document.createElement('iframe')
    frame.height = height
    frame.dataset.tile = ''
    if (other) frame.dataset.scheme = themeFor(primary).light ? 'dark' : 'light'
    frame.src = url(query, themeFor(frame).light)
    stage.append(frame)
    return frame
  }
  function resize() {
    const available = stage.clientWidth
    for (const option of width.options) option.disabled = Number(option.value) > available
    if (Number(width.value) > available) width.value = ''
    const pixels = Number(width.value)
    stage.style.setProperty('--preview-width', pixels ? pixels + 'px' : '100%')
    stage.classList.toggle('constrained', !!pixels)
    // Keep an explicit width exact even when comparing two large previews.
    stage.classList.toggle('paired', !!secondary && available >= 2 * (pixels || 300) + 12)
  }
  function sync() {
    const light = themeFor(primary).light
    const name = item.title + ' preview'
    primary.title = name + (secondary ? (light ? ' in light mode' : ' in dark mode') : '')
    if (secondary) {
      secondary.dataset.scheme = light ? 'dark' : 'light'
      secondary.title = name + (light ? ' in dark mode' : ' in light mode')
      post(secondary, themeFor(secondary))
    }
    compare.setAttribute('aria-pressed', !!secondary)
    find('.ref-compare').hidden = !secondary
    resize()
  }
  function renderValue(value) {
    const {literal, source} = withValue(item, value)
    const temp = document.createElement('template')
    temp.innerHTML = code(source)
    find('pre code').innerHTML = temp.content.querySelector('code').innerHTML
    find('.ref-details dl div:last-child dd code').textContent = literal
  }
  function onMessage(event) {
    if (event.origin !== location.origin || event.source !== primary.contentWindow || !event.data?.forma) return
    if (Number.isFinite(event.data.slider)) renderValue(event.data.slider)
  }
  function reset() {
    stage.replaceChildren()
    primary = newFrame()
    if (secondary) secondary = newFrame(true)
    if (doc.live) renderValue(parseFloat(item.args.at(-1)))
    sync()
  }
  width.onchange = resize
  compare.onclick = () => {
    if (secondary) {
      secondary.remove()
      secondary = null
    } else secondary = newFrame(true)
    sync()
  }
  find('[data-action=reset]').onclick = reset
  find('[data-action=png]').onclick = () => downloadPreview([...stage.children], item.slug, toast)
  reset()
  const observer = new MutationObserver(sync)
  observer.observe(document.documentElement, {attributes: true, attributeFilter: ['data-theme']})
  const bounds = new ResizeObserver(resize)
  bounds.observe(stage)
  if (doc.live) window.addEventListener('message', onMessage)
  return () => {
    observer.disconnect()
    bounds.disconnect()
    if (doc.live) window.removeEventListener('message', onMessage)
  }
}
