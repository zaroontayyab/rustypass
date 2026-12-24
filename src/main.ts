import { invoke } from "@tauri-apps/api/core";

const app = document.getElementById("app")!;
app.innerHTML = `
  <div style="padding:24px;font-family:sans-serif;background:#121212;color:#F5F5F5;min-height:100vh">
    <h1>RustyPass</h1>
    <p>Your passwords. Your machine. Your control.</p>
    <button id="create">Create vault</button>
    <input id="name" placeholder="vault name" />
    <input id="pw" type="password" placeholder="master password" />
    <pre id="out"></pre>
  </div>
`;
document.getElementById("create")!.addEventListener("click", async () => {
  const name = (document.getElementById("name") as HTMLInputElement).value;
  const pw = (document.getElementById("pw") as HTMLInputElement).value;
  const r = await invoke<string>("create_vault", { name, password: pw });
  document.getElementById("out")!.textContent = r;
});
