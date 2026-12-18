const FALLBACK = [
  { id: 1, name: "Basic Life Support (BLS)", category: "Emergency", note: "Rapid emergency pickup and hospital transport." },
  { id: 2, name: "Oxygen-Equipped Transfer", category: "Emergency", note: "On-board oxygen cylinder support during transit." },
  { id: 3, name: "Hospital-to-Hospital Transfer", category: "Patient Transfer", note: "Inter-facility patient movement across Durgapur." },
  { id: 4, name: "Discharge & Home Drop", category: "Patient Transfer", note: "Scheduled post-treatment drop to residence." },
  { id: 5, name: "Diagnostic & Dialysis Pickup", category: "Patient Transfer", note: "Routine clinic and scan centre round-trips." },
  { id: 6, name: "Stretcher & Wheelchair Assist", category: "Support", note: "Assisted boarding for limited-mobility patients." },
];

let wasm = null;
try {
  wasm = await import("./pkg/ambulance_wasm.js");
  await wasm.default();
} catch (e) {
  console.info("WASM unavailable, using fallback", e.message);
  wasm = null;
}

const getServices = (c) =>
  wasm
    ? JSON.parse(wasm.services_json(c))
    : FALLBACK.filter((s) => c === "All" || s.category === c);

const getCount = (ids) =>
  wasm
    ? wasm.checklist_count(ids.join(","))
    : new Set(ids.filter((id) => FALLBACK.some((s) => s.id === id))).size;

const cats = ["All", "Emergency", "Patient Transfer", "Support"];
let cur = "All";
let picks = [];
const tabs = document.getElementById("tabs");
const list = document.getElementById("items");
const cnt = document.getElementById("count");

function upd() {
  if (cnt) cnt.textContent = String(getCount(picks));
}

function render() {
  if (!tabs || !list) return;
  tabs.replaceChildren(
    ...cats.map((c) => {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = c;
      b.setAttribute("role", "tab");
      b.setAttribute("aria-selected", String(c === cur));
      b.onclick = () => {
        cur = c;
        render();
      };
      return b;
    })
  );
  list.replaceChildren(
    ...getServices(cur).map((s) => {
      const li = document.createElement("li");
      const info = document.createElement("div");
      info.className = "item-info";
      const title = document.createElement("strong");
      title.textContent = s.name;
      const meta = document.createElement("span");
      meta.className = "item-meta";
      meta.textContent = `${s.category} · ${s.note}`;
      info.append(title, meta);
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = "Add to Checklist";
      b.onclick = () => {
        picks.push(s.id);
        upd();
      };
      li.append(info, b);
      return li;
    })
  );
  upd();
}

const clearBtn = document.getElementById("clear");
if (clearBtn) {
  clearBtn.onclick = () => {
    picks = [];
    upd();
  };
}
render();
