(() => {
'use strict';

const HTML = `
<div class="ax-card">
  <section class="ax-l">
    <img class="ax-logo" src="/auth/logo.png" alt="Alumnx AI Labs">
    <h1 id="ax-auth-title">Which Alumnx jobs fit <mark>your résumé?</mark> Ask.</h1>
    <ul>
      <li>Answers from a curated Alumnx knowledge base, with source links</li>
      <li>Upload a PDF or DOCX to rank matching jobs. The file isn’t saved</li>
      <li>Stored questions and replies are encrypted</li>
    </ul>
    <form class="ax-form">
      <input class="ax-email" name="email" type="email" placeholder="Email" aria-label="Email" autocomplete="email" required>
      <input class="ax-pw" name="password" type="password" placeholder="Password" aria-label="Password" autocomplete="current-password" minlength="8" hidden disabled>
      <button type="submit" class="ax-go">Email me a magic link</button>
      <button type="button" class="ax-link ax-mode">Use a password instead</button>
      <button type="button" class="ax-ghost ax-guest">Continue as guest</button>
      <p class="ax-msg" role="status" aria-live="polite"></p>
    </form>
  </section>
  <section class="ax-r">
    <video class="ax-v" muted loop playsinline src="/alumnx-loop.mp4"></video>
    <button type="button" class="ax-round ax-x" aria-label="Close">✕</button>
    <button type="button" class="ax-round ax-p" aria-label="Pause video">❚❚</button>
  </section>
</div>`;

let dlg, v, msg, opts = {}, password = false;
const send = detail => document.dispatchEvent(new CustomEvent('alumnx-auth', { detail, cancelable: true }));

function syncVideoBtn() {
  if (!dlg || !v) return;
  const p = dlg.querySelector('.ax-p');
  p.textContent = v.paused ? '▶' : '❚❚';
  p.setAttribute('aria-label', v.paused ? 'Play video' : 'Pause video');
}

function setPasswordMode(usePass) {
  password = !!usePass;
  const pw = dlg.querySelector('.ax-pw');
  pw.hidden = !password;
  pw.required = password;
  pw.disabled = !password;
  dlg.querySelector('.ax-go').textContent = password ? 'Sign in' : 'Email me a magic link';
  dlg.querySelector('.ax-mode').textContent = password ? 'Use a magic link instead' : 'Use a password instead';
  msg.textContent = '';
}

function build() {
  dlg = document.createElement('dialog');
  dlg.className = 'ax-auth';
  dlg.id = 'ax-auth';
  dlg.setAttribute('aria-labelledby', 'ax-auth-title');
  // Static compile-time markup constant (no user input interpolated)
  dlg.innerHTML = HTML;
  document.body.append(dlg);

  const $ = s => dlg.querySelector(s);
  const form = $('.ax-form');
  v = $('.ax-v');
  msg = $('.ax-msg');

  const run = async (fn, data) => {
    const btns = [$('.ax-go'), $('.ax-mode'), $('.ax-guest')];
    btns.forEach(x => { x.disabled = true; });
    msg.textContent = 'Working…';
    try {
      if (!fn) throw new Error('Sign-in isn’t connected yet.');
      msg.textContent = (await fn(data)) || '';
    } catch (err) {
      msg.textContent = err && err.message ? err.message : 'Request failed.';
    }
    btns.forEach(x => { x.disabled = false; });
  };

  $('.ax-mode').onclick = () => setPasswordMode(!password);

  form.onsubmit = e => {
    e.preventDefault();
    const detail = {
      method: password ? 'password' : 'magic',
      mode: password ? 'password' : 'magic',
      email: $('.ax-email').value.trim(),
    };
    if (password) detail.password = $('.ax-pw').value;
    if (!send(detail)) return;
    run(opts.onSubmit, detail);
  };

  $('.ax-guest').onclick = () => {
    if (!send({ method: 'guest' })) { dlg.close(); return; }
    if (opts.onGuest) run(opts.onGuest);
    else dlg.close();
  };

  $('.ax-x').onclick = () => {
    send({ method: 'close' });
    dlg.close();
  };

  let bgDown = false;
  dlg.addEventListener('pointerdown', e => { bgDown = e.target === dlg; });
  dlg.addEventListener('click', e => {
    if (bgDown && e.target === dlg) {
      send({ method: 'close' });
      dlg.close();
    }
    bgDown = false;
  });

  v.onplay = v.onpause = syncVideoBtn;
  $('.ax-p').onclick = () => {
    if (v.paused) v.play().catch(syncVideoBtn);
    else v.pause();
  };

  dlg.onclose = () => {
    v.pause();
    syncVideoBtn();
  };

  $('.ax-logo').onerror = e => {
    e.target.replaceWith(Object.assign(document.createElement('b'), {
      className: 'ax-logo',
      textContent: 'Alumnx AI Labs',
    }));
  };

  setPasswordMode(false);
}

function open(o) {
  opts = o || opts;
  if (!dlg) build();
  if (dlg.open) return;
  msg.textContent = '';
  dlg.showModal();
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
    v.autoplay = false;
    v.pause();
    syncVideoBtn();
  } else {
    v.play().catch(syncVideoBtn);
    syncVideoBtn();
  }
}

function close() {
  if (dlg && dlg.open) dlg.close();
}

function setMessage(text) {
  if (msg) msg.textContent = text || '';
}

window.AlumnxAuth = { open, close, setMessage };
})();
