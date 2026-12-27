export const HOST_NAME = "com.rustypass.native";
export interface NativeRequest { version: number; id: string; type: string; payload?: any; }
export interface NativeResponse { id: string; success: boolean; data?: any; error?: string; }

let port: any = null;
export function connectNative(): any {
  if (!port) {
    port = (globalThis as any).browser.runtime.connectNative(HOST_NAME);
  }
  return port;
}

export function sendRequest(req: NativeRequest): Promise<NativeResponse> {
  return new Promise((resolve, reject) => {
    const p = connectNative();
    const listener = (msg: NativeResponse) => {
      if (msg.id === req.id) {
        p.onMessage.removeListener(listener);
        resolve(msg);
      }
    };
    p.onMessage.addListener(listener);
    p.postMessage(req);
    setTimeout(() => { p.onMessage.removeListener(listener); reject(new Error("timeout")); }, 10000);
  });
}

export function newId() { return crypto.randomUUID(); }
