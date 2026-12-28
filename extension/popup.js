document.addEventListener('DOMContentLoaded', async () => {
  const status = document.getElementById('status')!;
  const entriesDiv = document.getElementById('entries')!;

  // Check connection status
  try {
    chrome.runtime.sendNativeMessage('com.rustypass.native', { command: 'ping' }, (response) => {
      if (chrome.runtime.lastError) {
        status.textContent = 'Not connected to RustyPass desktop app';
        return;
      }
      status.textContent = 'Connected to RustyPass';
      // Get matching credentials for current tab
      chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => {
        if (tabs[0]?.url) {
          const origin = new URL(tabs[0].url).origin;
          chrome.runtime.sendMessage({ action: 'getMatchingCredentials', origin }, (resp) => {
            if (resp && resp.entries) {
              entriesDiv.innerHTML = resp.entries.map((e: any) => `
                <div class="entry">
                  <div class="entry-title">${e.title}</div>
                  <div class="entry-user">${e.username || ''}</div>
                </div>
              `).join('');
            }
          });
        }
      });
    });
  } catch (e) {
    status.textContent = 'Extension error: ' + e;
  }

  document.getElementById('genBtn')!.addEventListener('click', () => {
    chrome.runtime.sendMessage({ action: 'generatePassword', length: 16 }, (resp) => {
      if (resp && resp.password) {
        navigator.clipboard.writeText(resp.password);
        status.textContent = 'Password copied to clipboard';
      }
    });
  });
});
