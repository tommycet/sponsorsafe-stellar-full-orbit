const verifyButton = document.querySelector('#verify-proof');
const status = document.querySelector('#proof-status');
const badge = document.querySelector('#proof-badge');
const receiptLink = document.querySelector('#receipt-link');
const mobileToggle = document.querySelector('.menu-toggle');
const mobileMenu = document.querySelector('.mobile-menu');

const setText = (selector, value) => { const node = document.querySelector(selector); if (node) node.textContent = value; };
const formatAmount = (proof) => proof.payment_amount ? `${Number(proof.payment_amount).toFixed(2)} ${proof.asset}` : 'No payment';

function setProofState(label, kind = 'ready') {
  badge.className = `proof-badge ${kind}`;
  badge.innerHTML = `<i></i>${label}`;
}

async function loadProof(recheck = false) {
  verifyButton.disabled = true;
  setProofState(recheck ? 'Checking' : 'Loading', 'checking');
  status.textContent = recheck ? 'Re-querying Horizon…' : 'Loading the server proof…';
  try {
    const [proofResponse, verifyResponse] = await Promise.all([
      fetch('/api/proof', { cache: 'no-store' }),
      fetch('/api/verify', { cache: 'no-store' }),
    ]);
    const proof = await proofResponse.json();
    const verification = await verifyResponse.json();
    if (!proofResponse.ok || !verifyResponse.ok || !verification.verified) throw new Error(verification.error || 'Public proof could not be verified.');
    setText('#proof-amount', formatAmount(proof));
    setText('#proof-fee', `${proof.actual_fee_stroops} stroops`);
    setText('#proof-sponsor', `${proof.sponsor_before_num_sponsoring} → ${proof.sponsor_after_num_sponsoring}`);
    setText('#proof-agent', proof.agent_absent_after ? 'Account gone' : 'Still present');
    setText('#proof-hash', proof.outer_hash);
    setText('#proof-ledger', proof.inclusion_ledger ?? proof.ledger ?? '—');
    receiptLink.href = proof.explorer;
    setProofState('Verified', 'verified');
    status.textContent = 'Horizon returned a successful transaction with the expected final state.';
  } catch (error) {
    setProofState('Needs review', 'error');
    status.textContent = error.message || 'The public proof could not be checked.';
  } finally {
    verifyButton.disabled = false;
  }
}

verifyButton?.addEventListener('click', () => loadProof(true));
mobileToggle?.addEventListener('click', () => {
  const expanded = mobileToggle.getAttribute('aria-expanded') === 'true';
  mobileToggle.setAttribute('aria-expanded', String(!expanded));
  mobileMenu.hidden = expanded;
  document.body.classList.toggle('menu-open', !expanded);
});
mobileMenu?.querySelectorAll('a').forEach((link) => link.addEventListener('click', () => {
  mobileToggle?.setAttribute('aria-expanded', 'false');
  mobileMenu.hidden = true;
  document.body.classList.remove('menu-open');
}));

loadProof();
