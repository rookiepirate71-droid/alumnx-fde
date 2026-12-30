(() => {
  'use strict';
  const $ = id => document.getElementById(id);
  const messages = $('messages');
  const input = $('msg-input');
  const composer = $('composer');
  const send = $('btn-send');
  const attach = $('btn-attach');
  const make = (tag, text, cls) => {
    const node = document.createElement(tag);
    node.textContent = text;
    if (cls) node.className = cls;
    return node;
  };

  // app.js owns view selection, including changes via New chat and thread history.
  const tabs = [...document.querySelectorAll('.nav-pill[data-view]')];
  function syncTabs() {
    for (const tab of tabs) {
      const active = tab.classList.contains('active');
      tab.setAttribute('aria-selected', String(active));
      tab.tabIndex = active ? 0 : -1;
      if (active) tab.setAttribute('aria-current', 'page');
      else tab.removeAttribute('aria-current');
    }
  }
  new MutationObserver(syncTabs).observe(document.querySelector('.workspace-tabs'), {
    subtree: true, attributeFilter: ['class']
  });
  // Manual activation: moving focus shouldn't make a network request.
  tabs.forEach((tab, i) => tab.addEventListener('keydown', e => {
    const n = tabs.length;
    const next = { ArrowLeft: (i + n - 1) % n, ArrowRight: (i + 1) % n, Home: 0, End: n - 1 }[e.key];
    if (next === undefined || e.altKey || e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    tabs[next].focus();
  }));

  const workspace = $('workspace-body');
  const compact = matchMedia('(max-width: 1120px)');
  function syncActivity() {
    const expanded = !compact.matches && !workspace.classList.contains('right-collapsed');
    $('btn-toggle-right').setAttribute('aria-expanded', String(expanded));
    $('right-panel').hidden = !expanded;
  }
  new MutationObserver(syncActivity).observe(workspace, { attributeFilter: ['class'] });
  compact.addEventListener('change', syncActivity);
  syncActivity();

  // Open immediately, even if the local knowledge base is still loading.
  const drawer = document.querySelector('dialog.proof');
  const close = drawer.querySelector('.proof-close');
  const source = drawer.querySelector('.proof-src');
  const passages = drawer.querySelector('.proof-passages');
  let trigger = null;
  let knowledge;
  function heading(link) {
    return new URLSearchParams(link.hash.slice(1)).get('heading') || new URLSearchParams(link.search).get('heading');
  }
  messages.addEventListener('click', async e => {
    const link = e.target.closest('a.link-card');
    if (!link || e.defaultPrevented || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey || e.button !== 0) return;
    const id = heading(link);
    if (!id) return;
    e.preventDefault();
    trigger = link;
    source.href = link.href;
    passages.replaceChildren(make('p', 'Loading passages…', 'proof-empty'));
    drawer.showModal();
    drawer.scrollTop = 0;
    close.focus({ preventScroll: true });
    try {
      knowledge ??= fetch('/knowledge.json').then(r => {
        if (!r.ok) throw new Error('Source unavailable');
        return r.json();
      });
      const all = await knowledge;
      if (!drawer.open || trigger !== link) return;
      const hits = all.filter(k => k?.heading === id && k.answer);
      if (hits.length) {
        passages.replaceChildren(...hits.flatMap(k => [make('h4', k.title || 'Passage'), make('p', k.answer)]));
      } else {
        passages.replaceChildren(make('p', 'No preview for this section. Read it in the original document below.', 'proof-empty'));
      }
    } catch {
      knowledge = null; // Allow a later citation click to retry.
      if (drawer.open && trigger === link) {
        passages.replaceChildren(make('p', 'Couldn’t load the preview. Open the document below or try the citation again.', 'proof-empty'));
      }
    }
  });
  close.addEventListener('click', () => drawer.close());
  drawer.addEventListener('click', e => {
    if (e.target !== drawer) return;
    const r = drawer.getBoundingClientRect();
    if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) drawer.close();
  });
  // Native Escape, Close and backdrop all converge here. A reply can rebuild the log.
  drawer.addEventListener('close', () => {
    if (drawer.open) return;
    const link = trigger?.isConnected ? trigger : [...messages.querySelectorAll('a.link-card')].find(a => a.href === source.href);
    (link || input).focus({ preventScroll: true });
    trigger = null;
  });

  function enhanceReplies() {
    for (const link of messages.querySelectorAll('a.link-card')) {
      if (heading(link)) link.setAttribute('aria-haspopup', 'dialog');
    }
    for (const pill of messages.querySelectorAll('.msg-row.bot .cat-pill')) {
      if (pill.textContent.trim() !== 'Unanswered') continue;
      const bubble = pill.parentElement;
      if (bubble.querySelector('.ask-team')) continue;
      const question = bubble.parentElement.previousElementSibling?.querySelector('.bubble')?.firstChild?.textContent || '';
      const help = make('a', 'Ask the Alumnx team', 'ask-team');
      help.href = 'mailto:support@alumnx.com?subject=' + encodeURIComponent('Question the assistant couldn’t answer') + '&body=' + encodeURIComponent(question);
      bubble.insertBefore(help, bubble.querySelector('.turn-footer'));
    }
  }
  new MutationObserver(enhanceReplies).observe(messages, { childList: true });
  enhanceReplies();

  // The tour is nonmodal. Keep its three steps separate from the exit action.
  const tourBar = $('tour-bar');
  const tour = tourBar.querySelector('.tour');
  const steps = [...tour.querySelectorAll('button')];
  const start = document.querySelector('.tour-start');
  const samples = [document.querySelector('.prompt-chip').dataset.q, 'Will Alumnx sponsor my H-1B visa?'];
  function runStep(index) {
    if (send.disabled || attach.disabled) return;
    if (index === 2) {
      attach.click();
      return;
    }
    // app.js consumes the field synchronously. Don't send or discard an existing draft.
    const draft = input.value;
    input.value = samples[index];
    composer.requestSubmit();
    input.value = draft;
    steps[index].classList.add('done');
  }
  function hideTour() {
    if (tourBar.hidden) return;
    tourBar.hidden = tour.hidden = true;
    start.setAttribute('aria-expanded', 'false');
    if (start.getClientRects().length) start.focus();
    else input.focus({ preventScroll: true });
  }
  start.addEventListener('click', () => {
    tourBar.hidden = tour.hidden = false;
    start.setAttribute('aria-expanded', 'true');
    steps.forEach(step => step.classList.remove('done'));
    runStep(0);
    tourBar.querySelector('.tour-dismiss').focus({ preventScroll: true });
  });
  steps.forEach((step, i) => step.addEventListener('click', () => runStep(i)));
  tourBar.querySelector('.tour-dismiss').addEventListener('click', hideTour);
  document.addEventListener('keydown', e => {
    if (e.key !== 'Escape' || e.defaultPrevented || e.isComposing || document.querySelector('dialog[open]')) return;
    if (!tourBar.hidden && $('view-chat').classList.contains('active')) {
      e.preventDefault();
      hideTour();
    }
  });
  for (const id of ['btn-new-chat', 'btn-new-mobile']) {
    $(id).addEventListener('click', () => {
      if (send.disabled || attach.disabled) return;
      hideTour();
      // app.js normally scrolls to the latest reply; a fresh chat has none.
      $('chat-scroll').scrollTop = 0;
      input.focus({ preventScroll: true });
    });
  }

  // Protect drafts typed while waiting, including when app.js restores a failed sample.
  let draft = '';
  input.addEventListener('input', () => { draft = input.value; });
  const busyObserver = new MutationObserver(() => {
    const uploading = $('upload-label').textContent !== 'Upload résumé';
    const busy = send.disabled || uploading;
    composer.setAttribute('aria-busy', String(busy));
    attach.disabled = busy;
    // Retain keyboard focus on the active step while its reply is pending.
    steps.forEach(step => step.setAttribute('aria-disabled', String(busy)));
    if (busy) draft = input.value;
    else if (draft && draft !== input.value) input.value = draft;
    if (uploading && !tourBar.hidden) steps[2].classList.add('done');
  });
  busyObserver.observe(send, { attributeFilter: ['disabled'] });
  busyObserver.observe($('upload-label'), { childList: true });

  const deadline = new Date(document.querySelector('.hunt time').dateTime);
  function showDays() {
    const days = Math.ceil((deadline - Date.now()) / 864e5);
    document.querySelector('.hunt strong').textContent = days > 0
      ? `${days} ${days === 1 ? 'day' : 'days'} left` : 'Submissions closed';
  }
  showDays();
  document.addEventListener('visibilitychange', () => { if (!document.hidden) showDays(); });
})();
