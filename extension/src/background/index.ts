import { HOST_NAME, sendRequest, newId } from "../lib/nativeMessaging";

(globalThis as any).browser.runtime.onMessage.addListener((msg: any, _sender: any, sendResponse: any) => {
  if (msg?.type === "GET_STATUS") {
    sendRequest({ version: 1, id: newId(), type: "GET_STATUS" }).then(sendResponse).catch((e) => sendResponse({ success: false, error: String(e) }));
    return true;
  }
  if (msg?.type === "LIST_ENTRIES") {
    sendRequest({ version: 1, id: newId(), type: "LIST_ENTRIES" }).then(sendResponse).catch((e) => sendResponse({ success: false, error: String(e) }));
    return true;
  }
  if (msg?.type === "SEARCH") {
    sendRequest({ version: 1, id: newId(), type: "SEARCH_CREDENTIALS", payload: { query: msg.query || "", origin: msg.origin || "" } }).then(sendResponse).catch((e) => sendResponse({ success: false, error: String(e) }));
    return true;
  }
  if (msg?.type === "GET_CREDENTIAL") {
    sendRequest({ version: 1, id: newId(), type: "GET_CREDENTIAL", payload: { id: msg.id } }).then(sendResponse).catch((e) => sendResponse({ success: false, error: String(e) }));
    return true;
  }
  return false;
});
