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
  return new Promise((resolve, reject) => {
    let p: any;
    try {
      p = connectNative();
    } catch (e) {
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
      reject(new Error("Failed to post message to native host: " + (e as Error).message));
      return;
    }
    setTimeout(() => {
      p.onMessage.removeListener(listener);
      port = null;
      reject(new Error("timeout"));
    }, 10000);
  });
}

export function newId() { return crypto.randomUUID(); }
