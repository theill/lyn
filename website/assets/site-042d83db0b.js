// Everything the page needs to read is in the HTML; this adds the parts that answer a click or a key.
const $ = (id) => document.getElementById(id);
const still = matchMedia("(prefers-reduced-motion: reduce)");
document.querySelectorAll("[data-js]").forEach((e) => { e.hidden = false; });

// The weather rests while it is off screen.
if ("IntersectionObserver" in window) {
  const watch = new IntersectionObserver((all) => all.forEach((e) => e.target.classList.toggle("calm", !e.isIntersecting)));
  document.querySelectorAll("[data-weather]").forEach((e) => watch.observe(e));
}

document.querySelectorAll("[data-copy]").forEach((button) => {
  if (!navigator.clipboard) return;
  button.hidden = false;
  const label = button.textContent;
  let timer;
  button.addEventListener("click", () => navigator.clipboard.writeText(button.dataset.copy).then(() => {
    button.textContent = button.dataset.done;
    clearTimeout(timer);
    timer = setTimeout(() => { button.textContent = label; }, 2200);
  }, () => {}));
});

// Quit Lyn: the window sinks into the barley and the dev server carries on.
if ($("win")) {
  const paths = ["/", "/field", "/api/rain", "/barley.css", "/api/wind", "/field/3", "/main.ts"];
  const start = Date.now() - 9 * 1300;
  let count = 9, closedAt = null, timer;
  const draw = () => {
    [...$("log").children].forEach((row, i) => {
      const n = count - 8 + i;
      row.firstChild.textContent = new Date(start + n * 1300).toTimeString().slice(0, 8);
      row.childNodes[1].textContent = "  GET " + paths[(n * 5) % 7].padEnd(11) + "  ";
      row.lastChild.textContent = "  " + (2 + (n * 7) % 6) + " ms";
    });
    if (closedAt === null) return;
    const more = count - closedAt, say = $("gone-text").dataset;
    $("gone-text").textContent = more === 0 ? say.none : more === 1 ? say.one : say.many.replace("{n}", more);
  };
  const run = () => {
    clearInterval(timer);
    if (!still.matches) timer = setInterval(() => { if (!document.hidden) { count += 1; draw(); } }, 1300);
  };
  const toggle = () => {
    const quitting = closedAt === null;
    if (!quitting && still.matches) count += 5;
    closedAt = quitting ? count : null;
    $("win").classList.toggle("down", quitting);
    $("gone").hidden = !quitting;
    draw();
    if (quitting) $("open").focus({ preventScroll: true });
    else $("quit").focus({ preventScroll: true });
  };
  $("quit").hidden = false;
  $("quit").addEventListener("click", toggle);
  $("open").addEventListener("click", toggle);
  still.addEventListener("change", run);
  draw();
  run();
}

// A command, or an icon, goes to the front of the tab's stack of cards.
if ($("try")) {
  const tiles = document.querySelector(".tiles"), aliases = JSON.parse(tiles.dataset.aliases);
  const find = (name) => tiles.querySelector(`[data-icon="${CSS.escape(name)}"]`);
  let recent = ["claude", "vite", "git"];
  const show = (name) => {
    recent = [name, ...recent.filter((n) => n !== name)].slice(0, 3);
    $("stack").replaceChildren(...recent.map((n, i) => {
      const card = find(n).firstElementChild.cloneNode(true);
      card.setAttribute("class", "card card" + i);
      return card;
    }));
    $("tab-name").textContent = name;
  };
  $("try").hidden = false;
  $("cmd").addEventListener("input", (e) => {
    const word = e.target.value.trim().split(/\s+/)[0].split("/").pop().toLowerCase();
    const name = word && find(word) ? word : Object.hasOwn(aliases, word) ? aliases[word] : null;
    if (name && name !== recent[0]) show(name);
  });
  tiles.addEventListener("click", (e) => {
    const button = e.target.closest("[data-icon]");
    if (button) { $("cmd").value = button.dataset.icon; show(button.dataset.icon); }
  });
}

// Drag from dusk to morning.
if ($("compare")) {
  const range = $("compare").querySelector("input");
  const move = () => $("compare").style.setProperty("--split", range.value + "%");
  range.hidden = false;
  range.addEventListener("input", move);
  move();
}

// Synced panes: what one input gets, they all get.
if ($("sync")) {
  const inputs = [...$("sync").querySelectorAll("input")];
  const past = ["git status"];
  $("sync").addEventListener("input", (e) => inputs.forEach((i) => { if (i !== e.target) i.value = e.target.value; }));
  $("sync").addEventListener("keydown", (e) => {
    if (e.key !== "Enter" || e.isComposing || !e.target.value.trim()) return;
    past.push(e.target.value);
    inputs.forEach((i) => { i.value = ""; });
    $("sync").querySelectorAll(".past").forEach((p) => { p.textContent = past.slice(-3).map((c) => "❯ " + c).join("\n"); });
  });
}
