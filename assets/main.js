const steps = [...document.querySelectorAll('.guard-step')];
const runButtons = [...document.querySelectorAll('#run-demo-panel')];
const status = document.querySelector('#guard-status');
const message = document.querySelector('#run-message');
const menuToggle = document.querySelector('.menu-toggle');
const mobileMenu = document.querySelector('.mobile-menu');
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
let running = false;

function setStep(index, state, label) {
  const step = steps[index];
  step.classList.toggle('current', state === 'current');
  step.classList.toggle('done', state === 'done');
  step.querySelector('.step-state').textContent = label;
}

function setStatus(label, kind = 'ready') {
  status.className = `guard-status ${kind}`;
  status.innerHTML = `<i></i>${label}`;
}

async function post(path) {
  const response = await fetch(path, { method: 'POST' });
  if (!response.ok) throw new Error(`Request failed: ${path}`);
  return response.json();
}

async function runDemo() {
  if (running) return;
  running = true;
  runButtons.forEach((button) => { button.disabled = true; button.setAttribute('aria-busy', 'true'); });
  setStatus('Running', 'running');
  message.textContent = 'Opening the guard boundary…';
  steps.forEach((_, index) => setStep(index, index === 0 ? 'current' : '', index === 0 ? 'running' : 'waiting'));
  try {
    await post('/api/reset');
    await sleep(240);
    await post('/api/pause');
    setStep(0, 'done', 'paused');
    setStep(1, 'current', 'checking');
    await sleep(360);
    const ordinary = await post('/api/request/ordinary');
    if (ordinary.decision !== 'denied_paused') throw new Error('ordinary request was not denied');
    setStep(1, 'done', 'denied');
    setStep(2, 'current', 'checking');
    await sleep(360);
    const closeout = await post('/api/request/closeout');
    if (closeout.decision !== 'allowed_closeout_permit') throw new Error('closeout permit was not admitted');
    setStep(2, 'done', 'admitted once');
    setStep(3, 'current', 'checking');
    await sleep(360);
    const replay = await post('/api/request/closeout');
    if (replay.decision !== 'denied_closeout_consumed') throw new Error('replay was not denied');
    setStep(3, 'done', 'denied');
    setStatus('Boundary proven', 'success');
    message.textContent = 'Ordinary spend stopped. One closeout admitted. Replay denied.';
  } catch (error) {
    setStatus('Needs review', 'error');
    message.textContent = error.message || 'The guard demo could not finish.';
  } finally {
    runButtons.forEach((button) => { button.disabled = false; button.removeAttribute('aria-busy'); });
    running = false;
  }
}

runButtons.forEach((button) => button.addEventListener('click', runDemo));
document.addEventListener('keydown', (event) => { if (event.key === 'Enter' && !event.metaKey && !event.ctrlKey) runDemo(); });

menuToggle?.addEventListener('click', () => {
  const expanded = menuToggle.getAttribute('aria-expanded') === 'true';
  menuToggle.setAttribute('aria-expanded', String(!expanded));
  mobileMenu.hidden = expanded;
  document.body.classList.toggle('menu-open', !expanded);
});
mobileMenu?.querySelectorAll('a').forEach((link) => link.addEventListener('click', () => {
  menuToggle?.setAttribute('aria-expanded', 'false');
  mobileMenu.hidden = true;
  document.body.classList.remove('menu-open');
}));

fetch('/api/proof').then((response) => response.json()).then((proof) => {
  if (proof.explorer) document.querySelector('#receipt-link').href = proof.explorer;
}).catch(() => {});
