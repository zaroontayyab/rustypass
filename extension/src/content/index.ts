const pageOrigin = location.origin;
function detectForms() {
  const pw = document.querySelector('input[type="password"]') as HTMLInputElement | null;
  if (!pw) return;
  const form = pw.closest("form") || document.body;
  (globalThis as any).browser.runtime.sendMessage({ type: "SEARCH", query: "", origin: pageOrigin });
}
const obs = new MutationObserver(() => detectForms());
if (document.body) { obs.observe(document.body, { childList: true, subtree: true }); detectForms(); }
