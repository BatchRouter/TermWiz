const byId = id => document.getElementById(id);
const groups = [...document.querySelectorAll('.groups details')];
byId('filter').hidden = false;
byId('query').addEventListener('input', event => {
  const words = event.target.value.toLowerCase().trim().split(/\s+/).filter(Boolean);
  let count = 0;
  for (const group of groups) {
    let hits = 0;
    for (const li of group.querySelectorAll('li')) {
      li.hidden = !words.every(word => li.textContent.toLowerCase().includes(word));
      if (!li.hidden) hits++;
    }
    group.hidden = !hits;
    group.open = hits > 0 && words.length > 0;
    group.querySelector('summary span').textContent = hits;
    count += hits;
  }
  byId('count').textContent = !words.length ? '' : count ? count + ' of 100 features' : 'No matches. Try a shorter search.';
});
byId('views').hidden = false;
for (const button of byId('views').children) {
  button.onclick = () => {
    const src = 'assets/' + button.dataset.view + '.png';
    byId('shot').src = byId('zoom').href = byId('full').href = src;
    byId('shot').alt = {
      colors: 'TermWiz theme and ANSI color settings',
      frame: 'Wiz window frame, palette, corners and border controls',
      workspace: 'Vim and program output in split Bash panes',
    }[button.dataset.view];
    for (const tab of byId('views').children) tab.setAttribute('aria-pressed', tab === button);
  };
}
const copy = byId('copy');
if (navigator.clipboard) {
  copy.hidden = false;
  copy.onclick = async () => {
    try {
      await navigator.clipboard.writeText(copy.previousElementSibling.textContent);
      copy.textContent = 'Copied';
    } catch {
      const selection = window.getSelection();
      selection.selectAllChildren(copy.previousElementSibling);
      copy.textContent = 'Selected';
    }
    setTimeout(() => { copy.textContent = 'Copy'; }, 2000);
  };
}
