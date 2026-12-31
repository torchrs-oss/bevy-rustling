// The course site: copy buttons, search, the menu on small screens, the marker
// in the list of exercises, and a mark on the chapters this browser has opened.
(() => {
  const root = document.body.dataset.root || "./";
  const page = document.body.dataset.page || "";
  const $ = (sel, el = document) => el.querySelector(sel);
  const $$ = (sel, el = document) => [...el.querySelectorAll(sel)];

  // Copy. A terminal block copies its commands, not their output.
  for (const button of $$(".copy")) {
    button.addEventListener("click", () => {
      const block = button.closest(".code");
      let text = $("pre", block).innerText;
      if (block.classList.contains("term")) {
        const commands = text.split("\n").filter((l) => l.startsWith("$ ")).map((l) => l.slice(2));
        if (commands.length) text = commands.join("\n");
      }
      navigator.clipboard.writeText(text.replace(/\n$/, "")).then(() => {
        button.textContent = "copied";
        button.classList.add("done");
        setTimeout(() => { button.textContent = "copy"; button.classList.remove("done"); }, 1400);
      });
    });
  }

  // Pages opened, kept in this browser only.
  const key = "bevy-rustling-opened";
  let opened = [];
  try { opened = JSON.parse(localStorage.getItem(key) || "[]"); } catch {}
  if (document.body.classList.contains("chapter") && page.endsWith("/") && !opened.includes(page)) {
    opened.push(page);
    try { localStorage.setItem(key, JSON.stringify(opened)); } catch {}
  }
  for (const el of $$("[data-page]:not(body)")) if (opened.includes(el.dataset.page)) el.classList.add("read");

  // Menu.
  const menu = $(".menu");
  menu?.addEventListener("click", () => {
    const open = document.body.classList.toggle("open");
    menu.setAttribute("aria-expanded", String(open));
  });
  // Bring the current chapter into view in the sidebar without moving the page.
  const side = $(".side"), here = $(".side a[aria-current]");
  if (side && here) side.scrollTop = here.offsetTop - side.clientHeight / 2;

  // The list of what is on this page: mark the last heading above the fold.
  const links = $$(".toc a");
  if (links.length) {
    const heads = links.map((a) => document.getElementById(decodeURIComponent(a.getAttribute("href").slice(1))));
    let waiting = false;
    const mark = () => {
      waiting = false;
      let at = heads.findLastIndex((h) => h && h.getBoundingClientRect().top < 140);
      if (innerHeight + scrollY >= document.documentElement.scrollHeight - 4) at = heads.length - 1;
      links.forEach((a, i) => a.classList.toggle("on", i === at));
    };
    addEventListener("scroll", () => { if (!waiting) { waiting = true; requestAnimationFrame(mark); } }, { passive: true });
    mark();
  }

  // Search: every word must be found; a hit in the title counts most.
  const input = $("#q"), hits = $("#hits");
  let index = null, selected = -1;
  const load = () => index ? Promise.resolve(index) : fetch(root + "search.json").then((r) => r.json()).then((j) => (index = j));
  const esc = (s) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const search = (query) => {
    const words = query.toLowerCase().split(/\s+/).filter(Boolean);
    if (!words.length) return [];
    const found = [];
    for (const p of index) {
      const title = p.t.toLowerCase(), above = p.g.toLowerCase(), text = p.x.toLowerCase();
      let score = p.u.includes("#") ? 0 : 1, where = -1;
      for (const w of words) {
        const inTitle = title.includes(w), at = text.indexOf(w);
        if (!inTitle && at < 0 && !above.includes(w)) { score = -1; break; }
        score += (inTitle ? 12 : 0) + (above.includes(w) ? 3 : 0) + (at >= 0 ? Math.min(text.split(w).length - 1, 5) : 0);
        if (where < 0 && at >= 0) where = at;
      }
      if (score > 0) found.push({ p, score, where });
    }
    return found.sort((a, b) => b.score - a.score).slice(0, 10);
  };
  const show = (query) => {
    selected = -1;
    if (!query.trim()) { hits.hidden = true; return; }
    const found = search(query);
    const pattern = new RegExp("(" + query.trim().split(/\s+/).map((w) => w.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|") + ")", "gi");
    // Split before escaping, so that a search for "amp" does not match inside "&amp;".
    const marked = (s) => s.split(pattern).map((part, i) => i % 2 ? `<mark>${esc(part)}</mark>` : esc(part)).join("");
    hits.innerHTML = found.length ? found.map(({ p, where }) => {
      const from = Math.max(0, where - 50);
      const snippet = (from ? "…" : "") + p.x.slice(from, from + 130) + (p.x.length > from + 130 ? "…" : "");
      return `<a href="${root}${p.u}"><strong>${marked(p.t)}</strong><em>${esc(p.g)}</em><small>${marked(snippet)}</small></a>`;
    }).join("") : `<div class="none">Nothing found for “${esc(query)}”.</div>`;
    hits.hidden = false;
  };
  const update = () => load().then(() => show(input.value)).catch(() => {});
  input?.addEventListener("focus", update);
  input?.addEventListener("input", update);
  input?.addEventListener("keydown", (e) => {
    const items = $$("a", hits);
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      selected = (selected + (e.key === "ArrowDown" ? 1 : -1) + items.length) % (items.length || 1);
      items.forEach((a, i) => a.classList.toggle("sel", i === selected));
      items[selected]?.scrollIntoView({ block: "nearest" });
    } else if (e.key === "Enter" && items.length) {
      hits.hidden = true;
      location.href = items[Math.max(selected, 0)].href;
    } else if (e.key === "Escape") {
      hits.hidden = true;
      input.blur();
    }
  });
  document.addEventListener("click", (e) => {
    if (!e.target.closest(".search") || e.target.closest(".hits a")) hits.hidden = true;
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "/" && !/^(INPUT|TEXTAREA)$/.test(document.activeElement.tagName)) { e.preventDefault(); input.focus(); }
  });
})();
