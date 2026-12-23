"use strict";

/*
 * Callout boxes for mdBook.
 *
 * Gives every callout the same box as the os-shells and expected-result
 * blocks: a coloured header holding a collapse chevron, an icon and a label,
 * above a tinted body, with a 1px outline in the header's colour.
 *
 * - mdBook's own admonitions, NOTE, TIP, IMPORTANT, WARNING and CAUTION.
 *   mdBook renders each as a blockquote with the class blockquote-tag-<kind>,
 *   whose first paragraph holds its icon and label; this script keeps both and
 *   builds the box around the rest.
 * - [!WHY]: why a step is done.
 * - [!ELEVATED]: commands, and their results, that need administrator or root
 *   rights. It wraps the blocks themselves, so they keep their own headers.
 *
 * mdBook does not know [!WHY] or [!ELEVATED], so it renders a plain blockquote
 * with the tag as its first paragraph; this script removes the tag.
 *
 * Callouts can nest, such as a NOTE inside an ELEVATED box. Each is built in
 * document order, outer first; moving an element keeps its event listeners, so
 * this can run before or after the scripts that build code blocks.
 *
 * Wrapped in a function so nothing leaks into the page's global scope.
 */
(() => {
  const SVG_NAMESPACE = "http://www.w3.org/2000/svg";
  const MDBOOK_TAG_PREFIX = "blockquote-tag-";
  const MDBOOK_TITLE_CLASS = "blockquote-tag-title";

  // The callouts this script adds, by the tag on their first line. Each icon
  // is drawn inline as stroked paths, so it also shows when the book is opened
  // straight from disk.
  const CUSTOM = {
    "[!WHY]": {
      kind: "why",
      label: "Why",
      // A circled question mark.
      icon: ["circle:8,8,7", "M6 6.2a2 2 0 1 1 2.8 1.8c-.5.3-.8.6-.8 1.2v.6", "M8 11.6v.2"],
    },
    "[!ELEVATED]": {
      kind: "elevated",
      label: "Elevated: needs administrator or root rights",
      // A shield with a tick.
      icon: ["M8 1.2 2.6 3.2v4.1c0 3.2 2.2 6 5.4 7.4 3.2-1.4 5.4-4.2 5.4-7.4V3.2Z", "M5.6 8l1.7 1.7 3.1-3.3"],
    },
  };

  let boxCount = 0;

  function createIcon(parts) {
    const svg = document.createElementNS(SVG_NAMESPACE, "svg");
    svg.setAttribute("viewBox", "0 0 16 16");
    svg.setAttribute("focusable", "false");
    svg.setAttribute("class", "callout-icon callout-icon--stroke");

    for (const part of parts) {
      if (part.startsWith("circle:")) {
        const [cx, cy, r] = part.slice("circle:".length).split(",");
        const circle = document.createElementNS(SVG_NAMESPACE, "circle");
        circle.setAttribute("cx", cx);
        circle.setAttribute("cy", cy);
        circle.setAttribute("r", r);
        svg.append(circle);
      } else {
        const path = document.createElementNS(SVG_NAMESPACE, "path");
        path.setAttribute("d", part);
        svg.append(path);
      }
    }

    return svg;
  }

  function createToggle(body, box, label) {
    const name = label.toLowerCase();
    const button = document.createElement("button");
    button.className = "callout-toggle";
    button.type = "button";
    button.setAttribute("aria-controls", body.id);
    button.setAttribute("aria-expanded", "true");
    button.setAttribute("aria-label", `Collapse ${name}`);
    button.title = `Collapse ${name}`;

    const chevron = document.createElement("span");
    chevron.setAttribute("aria-hidden", "true");
    chevron.textContent = "▾";
    button.append(chevron);

    button.addEventListener("click", () => {
      const collapse = button.getAttribute("aria-expanded") === "true";
      const action = collapse ? "Expand" : "Collapse";
      body.hidden = collapse;
      box.classList.toggle("is-collapsed", collapse);
      button.setAttribute("aria-expanded", String(!collapse));
      button.setAttribute("aria-label", `${action} ${name}`);
      button.title = `${action} ${name}`;
      chevron.textContent = collapse ? "▸" : "▾";
    });

    return button;
  }

  // Replaces a blockquote, whose tag or title is already removed, with a box.
  function buildBox(quote, kind, label, icon) {
    boxCount += 1;

    const box = document.createElement("div");
    box.className = `callout callout--${kind}`;

    const body = document.createElement("div");
    body.className = "callout-content";
    body.id = `callout-body-${boxCount}`;

    while (quote.firstChild) {
      body.append(quote.firstChild);
    }

    icon.setAttribute("aria-hidden", "true");

    const labelElement = document.createElement("span");
    labelElement.className = "callout-label";
    labelElement.textContent = label;

    const title = document.createElement("span");
    title.className = "callout-title";
    title.append(icon, labelElement);

    const header = document.createElement("div");
    header.className = "callout-header";
    header.append(createToggle(body, box, label), title);

    box.append(header, body);
    quote.replaceWith(box);
  }

  // One of mdBook's own admonitions: keep its icon and label.
  function buildMdbookBox(quote) {
    const tagClass = [...quote.classList].find((name) => name.startsWith(MDBOOK_TAG_PREFIX));
    const title = quote.querySelector(`:scope > .${MDBOOK_TITLE_CLASS}`);

    if (!tagClass || !title) {
      return;
    }

    const kind = tagClass.slice(MDBOOK_TAG_PREFIX.length);
    const label = title.textContent.trim();
    const icon = title.querySelector("svg") || createIcon([]);
    icon.removeAttribute("width");
    icon.removeAttribute("height");
    icon.setAttribute("class", "callout-icon");
    title.remove();

    buildBox(quote, kind, label, icon);
  }

  function initializeCallouts() {
    // A static list in document order, so an outer callout is built before
    // the callouts inside it, which it moves without detaching from the page.
    for (const quote of document.querySelectorAll("main blockquote")) {
      if (quote.classList.contains("blockquote-tag")) {
        buildMdbookBox(quote);
        continue;
      }

      const marker = quote.firstElementChild;
      const custom = marker && CUSTOM[marker.textContent.trim()];

      if (!custom) {
        continue;
      }

      marker.remove();
      buildBox(quote, custom.kind, custom.label, createIcon(custom.icon));
    }
  }

  try {
    initializeCallouts();
  } catch (error) {
    console.error("Callout boxes could not be initialized.", error);
  }
})();
