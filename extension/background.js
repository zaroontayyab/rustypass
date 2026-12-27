// RustyPass extension background service worker
chrome.runtime.onMessage.addListener((request, sender, sendResponse) => {
  if (request.action === 'getMatchingCredentials') {
    // Native messaging to desktop app
    chrome.runtime.sendNativeMessage('com.rustypass.host', {
      command: 'get_credentials',
      origin: request.origin
    }, (response) => {
      sendResponse(response);
    });
    return true;
  }
  if (request.action === 'generatePassword') {
    chrome.runtime.sendNativeMessage('com.rustypass.host', {
      command: 'generate_password',
      length: request.length || 16
    }, (response) => {
      sendResponse(response);
    });
    return true;
  }
  return false;
});
