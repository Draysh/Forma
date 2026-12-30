// Display names stay human. Search also understands what someone is trying to do.
const aliases = {
  'pixel-icons':'pixel icons symbols iconography glyphs glyph',
  'button-icon-button':'push button click action',
  'switch-checkbox':'check box boolean toggle',
  'color-palette':'color picker colour picker color swatches palette hue',
  'search-select':'combobox combo box dropdown autocomplete',
  'text-field':'input textbox text box',
  'one-time-code':'otp verification passcode pin',
  'tag-input':'tags tokens',
  'time-picker':'clock hours minutes',
  'segmented-control':'tabs segments segments with icons',
  'now-playing':'media player play pause music',
  'undo-toast':'notification snackbar',
  'dialog':'modal popup',
  'tooltip':'hint',
  'slider':'precise slider range volume',
  'histogram-slider':'silk HistogramStyle::Silk bins distribution',
  'pixel-loaders':'waveform reveal',
  'image-comparison':'before after wipe',
  'keycaps':'keyboard hotkeys',
  'spring-motion':'animation physics damping',
  'sortable-table':'data grid datagrid rows columns',
  'spinner-skeleton':'preset loading placeholder',
  'line-bar':'graph plot',
  'file-tree':'folders treeview explorer',
  'feature-flags':'settings preferences',
  'reorderable-list':'drag and drop',
  'countdown':'timer',
}
const synonyms={
  Pencil:'edit write rename draw', Scissors:'split cut', Previous:'previous track skip back', Next:'next track skip forward',
  FirstFrame:'jump to start beginning', LastFrame:'jump to end',
  PreviousFrame:'step back', NextFrame:'step forward', PreviousCut:'previous edit', NextCut:'next edit',
  Search:'find magnify zoom', Copy:'clipboard duplicate', Remove:'delete trash bin', Done:'check tick success',
  Play:'start resume', Pause:'suspend', Repeat:'loop', Restart:'replay play from start', Muted:'silent volume off', Speaker:'volume sound audio',
  MenuBars:'hamburger menu', More:'ellipsis options overflow', Open:'external link', ArrowLeft:'back',
  Close:'cancel dismiss x', Heart:'like favorite', Star:'bookmark', Settings:'preferences gear cog', Swatches:'color picker palette',
  Brackets:'code source', Vial:'accent color', Maximize:'fullscreen', Cinema:'theater fullscreen',
  Reset:'restore', Grid:'grid view gallery', Sidebar:'left panel', SidebarRight:'right panel', Cabin:'home house'
}
const words=s=>s.replace(/([a-z])([A-Z])/g,'$1 $2').toLowerCase().replace(/[^a-z0-9]+/g,' ').trim()
const compact=s=>words(s).replaceAll(' ','')
export function iconMatch(name,family,term){
  const q=words(term.replace(/^glyph::/i,''))
  if(!q)return true
  const keyword=compact(q)
  return compact(name).includes(keyword)||words(family)===q||
    (synonyms[name]||'').split(' ').some(word=>word.startsWith(q))||
    (synonyms[name]||'').includes(q)
}

export function searchIndex({items,groups,chapters,extra,examples,families}){
  const icons=items.find(t=>t.slug==='pixel-icons')
  return [
    ...items.map(t=>[t.slug==='pixel-icons'?'Icons':t.slug==='pixel-loaders'?'Loaders':t.title,groups[t.section].title,t.path,t.method+' '+(aliases[t.slug]||'')]),
    ...chapters.map(c=>[c.name,'API guide','#/guide/'+c.id,'rust api']),
    ...extra.map(([t,k,d])=>[t,'In context','#/examples/'+k,d]),
    ...examples.map(([k,t,d])=>[t,'Examples','#/examples/'+k,d]),
    ['Get started','Guide','#/guide','install sdk setup quickstart first control'],
    ['Changelog','Guide','#/changelog','release notes version changes updates'],
    ...families.flatMap(({icons:marks})=>marks.map(({name})=>[
      name.replace(/([a-z])([A-Z])/g,'$1 $2'),'Icon',icons.path+'/'+name,'glyph '+(synonyms[name]||''),name
    ]))
  ].map(row=>({row,title:words(row[0]),topic:words(row[1]),tags:words(row[3])}))
}
export function lookup(index,value){
  const term=value.trim().replace(/^(?:controls|canvas|glyph)::/i,'')
  const q=words(term), flat=compact(q)
  if(term&&!q)return []
  const hits=[]
  for(const {row,title,topic,tags} of index){
    if(/^glyph::/i.test(value)&&!row[4])continue
    const score=!q?1:title===q||compact(title)===flat?10:title.startsWith(q)?9:
      (' '+tags+' ').includes(' '+q+' ')?8:title.includes(q)?7:
      tags.includes(q)?5:topic.startsWith(q)?4:0
    if(score)hits.push({row,score})
  }
  return hits.sort((a,b)=>b.score-a.score).map(h=>h.row)
}

// Lead each family with a working example and a specific thing to try.
export const spotlights={
  selection:['switch-checkbox','Turn one option on and compare the feedback from a switch and a checkbox.','components'],
  actions:['button-icon-button','Try the same action with a label or a single symbol.','components'],
  inputs:['text-field','Give a preset a name. Try editing in the middle of the text.','components'],
  sliders:['slider','Drag to set the value, then fine-tune it with the arrow keys.','reel'],
  pickers:['time-picker','Change the hour and watch the sky follow the clock.','quiet'],
  navigation:['document-tabs','Close a document and bring it back without leaving the tab strip.','postcards'],
  overlays:['dialog','Open the dialog and try returning to the trigger with Escape.','system'],
  feedback:['undo-toast','Try an action and take it back before the message disappears.','postcards'],
  data:['sortable-table','Change the column order by sorting on a heading.','clips'],
  charts:['line-bar','Switch between two views of the same series.','system'],
  planning:['week-strip','Choose a different day without leaving the week.','quiet'],
  media:['image-comparison','Slide the handle across the image to compare both treatments.','cutroom'],
  motion:['keycaps','Press a key and watch the surface settle into its well.','keyboard'],
  assistant:['suggestions','Pick a suggestion to start a conversation.','components'],
  developer:['feature-flags','Change a flag and check the new state.','system'],
  instruments:['waveform','Follow the playhead through a recording.','reel'],
  basics:['pixel-icons','Explore the symbol library and copy a glyph name for Rust.','theme']
}
