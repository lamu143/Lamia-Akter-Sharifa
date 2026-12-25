"use strict";
// Runs before the first paint, so a saved light theme never flashes dark.
try {
    document.documentElement.dataset.theme = localStorage.getItem("theme") === "light" ? "light" : "dark";
}
catch {
    // Storage can be blocked. Dark is the default anyway.
    document.documentElement.dataset.theme = "dark";
}
