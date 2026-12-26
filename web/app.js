import init, { run_which } from "./pkg/cli_which.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const cmdEl = document.getElementById("cmdInput");
const pathEl = document.getElementById("pathInput");
const flagA = document.getElementById("flagA");
const foundBadge = document.getElementById("foundBadge");
const mChecked = document.getElementById("mChecked");
const mCount = document.getElementById("mCount");
let ready = false;

function run() {
  if (!ready) return;
  const res = JSON.parse(run_which(cmdEl.value, pathEl.value, flagA.checked));
  foundBadge.textContent = res.found ? "Exit 0 (Found)" : "Exit 1 (Missing)";
  mChecked.textContent = String(res.checked);
  mCount.textContent = String(res.count);
  terminalEl.textContent = res.report;
}

for (const btn of document.querySelectorAll("[data-cmd]")) {
  btn.addEventListener("click", () => {
    cmdEl.value = btn.dataset.cmd;
    run();
  });
}
cmdEl.addEventListener("input", run);
pathEl.addEventListener("input", run);
flagA.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
