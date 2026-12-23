/*
 * Leaves three themes on mdBook's menu: Light, Dark and Rust.
 *
 * Until a reader picks one, mdBook follows their system: Light or Dark.
 */
(function () {
  "use strict";

  const LABELS = { light: "Light", coal: "Dark", rust: "Rust" };
  const PREFIX = "mdbook-theme-";

  const list = document.getElementById("mdbook-theme-list");
  if (!list) {
    return;
  }

  const removed = [];
  list.querySelectorAll("button.theme").forEach((button) => {
    const theme = button.id.slice(PREFIX.length);
    if (theme in LABELS) {
      button.textContent = LABELS[theme];
    } else {
      removed.push(theme);
      button.closest("li").remove();
    }
  });
  // In the order above, so that the arrow keys follow what is on screen.
  Object.keys(LABELS).forEach((theme) => {
    list.append(document.getElementById(`${PREFIX}${theme}`).closest("li"));
  });

  // A reader may have picked one of the others before, which were all dark.
  const root = document.documentElement;
  if (removed.some((theme) => root.classList.contains(theme))) {
    document.getElementById(`${PREFIX}coal`).click();
  }

  // Marks the theme in use, which mdBook would do on "Auto".
  function markCurrent() {
    list.querySelectorAll("button.theme").forEach((button) => {
      const current = root.classList.contains(button.id.slice(PREFIX.length));
      button.classList.toggle("theme-selected", current);
    });
  }

  markCurrent();
  new MutationObserver(markCurrent).observe(root, { attributeFilter: ["class"] });
})();
