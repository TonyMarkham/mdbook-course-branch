"use strict";

/*
 * Edit blocks, the file tree and the sidebar for mdbook-course-branch.
 *
 * The page's HTML already holds all the text. This adds the chevrons, the copy
 * buttons, the "Done" ticks, and the highlight on the file being read.
 *
 * A lecture's page has crates, holding files, holding edits. Its "Finished code"
 * page has crates holding whole files, and the file tree.
 *
 * A section in the sidebar has no page of its own, so its name opens and closes
 * it, as its chevron does.
 */
(() => {
  const COPIED_MS = 1500;
  const STORAGE_PREFIX = "course-done:";
  // A file is being read once its top passes this share of the window's height.
  const READING_LINE = 0.35;

  function addChevron(block) {
    const head = block.querySelector(".course-head");
    const body = block.querySelector(".course-body");
    // The block of an unchanged file has no body to collapse.
    if (!body) {
      return;
    }
    const name = head.textContent.trim().replace(/\s+/g, " ");
    const button = document.createElement("button");
    button.type = "button";
    button.className = "course-chevron";
    button.setAttribute("aria-label", name);
    button.setAttribute("aria-expanded", "true");
    button.addEventListener("click", () => setOpen(block, body.hidden));
    head.prepend(button);
  }

  function setOpen(block, open) {
    const body = block.querySelector(".course-body");
    if (body) {
      body.hidden = !open;
      block.querySelector(".course-chevron").setAttribute("aria-expanded", String(open));
    }
  }

  // Tries the Clipboard API first. When it is missing or refused, falls back to
  // a hidden textarea.
  async function copyText(text) {
    if (navigator.clipboard && window.isSecureContext) {
      try {
        await navigator.clipboard.writeText(text);
        return true;
      } catch {
        // Fall through to the textarea.
      }
    }

    const helper = document.createElement("textarea");
    helper.value = text;
    helper.style.position = "fixed";
    helper.style.opacity = "0";
    document.body.append(helper);
    helper.select();
    const copied = document.execCommand("copy");
    helper.remove();
    return copied;
  }

  // The button sits on the instruction above the code it copies, or in the
  // file's header when the code is the whole file.
  function addCopyButton(code) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "course-copy";
    button.textContent = "Copy";
    button.addEventListener("click", async () => {
      const copied = await copyText(code.dataset.code);
      button.textContent = copied ? "Copied" : "Copy failed";
      setTimeout(() => { button.textContent = "Copy"; }, COPIED_MS);
    });
    if (code.classList.contains("course-whole")) {
      code.closest(".course-one-file").querySelector(".course-head").append(button);
    } else {
      code.previousElementSibling.append(button);
    }
  }

  function addDone(step) {
    const key = `${STORAGE_PREFIX}${location.pathname}#${step.id}`;
    const label = document.createElement("label");
    const box = document.createElement("input");
    label.className = "course-done";
    box.type = "checkbox";
    // Storage can be blocked. The tick then lasts until the page is closed.
    try {
      box.checked = localStorage.getItem(key) !== null;
    } catch {
      box.checked = false;
    }
    box.addEventListener("change", () => {
      try {
        if (box.checked) {
          localStorage.setItem(key, "1");
        } else {
          localStorage.removeItem(key);
        }
      } catch {
        // Nothing to do: the tick still shows.
      }
    });
    label.append(box, "Done");
    step.querySelector(".course-body").append(label);
  }

  // Where a link in the tree goes. A crate's first file stands for the crate,
  // so the reader sees which crate they are in.
  function placeOf(file) {
    const crate = file.closest(".course-crate");
    return crate.querySelector(".course-one-file") === file ? crate : file;
  }

  function followReader(files, links) {
    let chosen = null;

    function mark(file) {
      for (const link of links) {
        if (file && link.hash === `#${file.id}`) {
          link.setAttribute("aria-current", "true");
        } else {
          link.removeAttribute("aria-current");
        }
      }
    }

    function update() {
      const line = window.innerHeight * READING_LINE;
      const passed = files.filter((file) => placeOf(file).getBoundingClientRect().top <= line);
      mark(chosen ?? passed.at(-1));
    }

    function goTo(file) {
      setOpen(file.closest(".course-crate"), true);
      setOpen(file, true);
      placeOf(file).scrollIntoView();
      chosen = file;
      update();
    }

    for (const link of links) {
      link.addEventListener("click", (event) => {
        const file = files.find((candidate) => link.hash === `#${candidate.id}`);
        const newTab = event.ctrlKey || event.metaKey || event.shiftKey;
        if (file && !newTab) {
          event.preventDefault();
          history.pushState(null, "", link.hash);
          goTo(file);
        }
      });
    }

    // A file near the end of the page may not reach the reading line, so a
    // clicked file stays marked until the reader scrolls.
    for (const event of ["wheel", "touchmove", "keydown", "pointerdown"]) {
      window.addEventListener(event, () => { chosen = null; }, { passive: true });
    }
    window.addEventListener("scroll", update, { passive: true });
    window.addEventListener("resize", update);
    update();
  }

  function addSectionName(name) {
    const chevron = name.parentElement.querySelector(".chapter-fold-toggle");
    if (!chevron) {
      return;
    }
    const item = name.closest(".chapter-item");
    const showState = () => {
      name.setAttribute("aria-expanded", String(item.classList.contains("expanded")));
    };
    name.classList.add("course-section");
    name.setAttribute("role", "button");
    name.tabIndex = 0;
    name.addEventListener("click", () => chevron.click());
    name.addEventListener("keydown", (event) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        chevron.click();
      }
    });
    chevron.addEventListener("click", showState);
    showState();
  }

  document.querySelectorAll(".chapter-link-wrapper > span").forEach(addSectionName);

  const steps = [...document.querySelectorAll(".course-step")];
  steps.forEach(addChevron);
  steps.forEach(addDone);
  document.querySelectorAll(".course-panel, .course-group").forEach(addChevron);
  document.querySelectorAll("[data-code]").forEach(addCopyButton);

  const links = [...document.querySelectorAll(".course-files a")];
  if (links.length > 0) {
    followReader([...document.querySelectorAll(".course-one-file")], links);
  }
})();
