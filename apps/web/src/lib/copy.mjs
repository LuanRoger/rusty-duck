export function setupCopy(win) {
    const doc = win.document;
    const value = doc.getElementById("result")?.textContent;
    if (!value) return;

    const button = doc.getElementById("copy");
    const preference = doc.getElementById("auto-copy");
    const status = doc.getElementById("copy-status");
    const key = "rusty-duck:auto-copy";

    try {
        preference.checked = win.localStorage.getItem(key) === "true";
    } catch {
        preference.checked = false;
    }

    preference.addEventListener("change", () => {
        try {
            win.localStorage.setItem(key, String(preference.checked));
            status.textContent = "";
        } catch {
            preference.checked = false;
            status.textContent = "Could not save your preference.";
        }
    });

    let attempted = false;
    async function copy() {
        attempted = true;
        button.disabled = true;
        status.textContent = "";
        try {
            await win.navigator.clipboard.writeText(value);
            status.textContent = "Copied!";
        } catch {
            status.textContent = "Could not copy. Try Copy again or select the result.";
        } finally {
            button.disabled = false;
        }
    }

    button.addEventListener("click", copy);
    if (!preference.checked || win.performance.getEntriesByType("navigation")[0]?.type === "back_forward") return;
    function onFocus() {
        if (!attempted && preference.checked && doc.visibilityState === "visible" && doc.hasFocus()) {
            void copy();
        }
    }
    win.addEventListener("pagehide", () => { attempted = true; }, { once: true });
    win.addEventListener("focus", onFocus);
    doc.addEventListener("visibilitychange", onFocus);

    onFocus();
}
