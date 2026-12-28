export const HOST_NAME = "com.rustypass.native";
export interface NativeRequest { version: number; id: string; type: string; payload?: any; }
export interface NativeResponse { id: string; success: boolean; data?: any; error?: string; }

let port: any = null;

function connectNative(): any {
  if (port) {
    return port;
  }
  port = (globalThis as any).browser.runtime.connectNative(HOST_NAME);
  port.onDisconnect.addListener(() => {
    port = null;
  });
  return port;
}

export function sendRequest(req: NativeRequest): Promise<NativeResponse> {
  const attempt = (retries: number): Promise<NativeResponse> => new Promise((resolve, reject) => {
    let p: any;
    try {
      p = connectNative();
    } catch (e) {
      if (retries > 0) { setTimeout(() => attempt(retries - 1).then(resolve).catch(reject), 100); return; }
      reject(new Error("Failed to connect to native host: " + (e as Error).message));
      return;
    }
    const listener = (msg: NativeResponse) => {
      if (msg.id === req.id) {
        p.onMessage.removeListener(listener);
        resolve(msg);
      }
    };
    p.onMessage.addListener(listener);
    try {
      p.postMessage(req);
    } catch (e) {
      p.onMessage.removeListener(listener);
      port = null;
      if (retries > 0) { setTimeout(() => attempt(retries - 1).then(resolve).catch(reject), 100); return; }
      reject(new Error("Failed to post message to native host: " + (e as Error).message));
      return;
    }
    setTimeout(() => {
      p.onMessage.removeListener(listener);
      port = null;
      if (retries > 0) { attempt(retries - 1).then(resolve).catch(reject); return; }
      reject(new Error("timeout"));
    }, 1000);
  });
  return attempt(3);
}

export function newId() { return crypto.randomUUID(); }
