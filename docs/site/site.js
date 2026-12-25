// Puts the page's words in the chosen language. The choice stays in this browser only.
const words = JSON.parse(document.getElementById("words").textContent);
function show(lang) {
  if (!words[lang]) lang = "en";
  document.documentElement.lang = lang;
  for (const el of document.querySelectorAll("[data-t]")) {
    const text = words[lang][el.dataset.t];
    if (text) el.textContent = text;
  }
  for (const body of document.querySelectorAll("[data-body]")) {
    body.hidden = body.dataset.body !== lang;
  }
  for (const button of document.querySelectorAll(".lang button")) {
    button.setAttribute("aria-pressed", String(button.dataset.lang === lang));
  }
  const anchor = location.hash.slice(1);
  if (anchor) {
    const target = document.getElementById(`${lang}--${anchor}`) || document.getElementById(anchor);
    if (target) target.scrollIntoView();
  }
  try { localStorage.setItem("lang", lang); } catch (error) { console.warn("Language not kept:", error); }
}
let saved = null;
try { saved = localStorage.getItem("lang"); } catch (error) { console.warn("Language not read:", error); }
for (const button of document.querySelectorAll(".lang button")) {
  button.addEventListener("click", () => show(button.dataset.lang));
}
show(saved || navigator.language.slice(0, 2));
// An address typed or shared with ".html" is shown without it.
if (location.hostname.endsWith(".github.io") && location.pathname.endsWith(".html")) {
  const path = location.pathname.replace(/(index)?\.html$/, "");
  history.replaceState(null, "", path + location.search + location.hash);
}
