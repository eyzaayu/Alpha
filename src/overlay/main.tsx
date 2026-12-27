import React from "react";
import ReactDOM from "react-dom/client";
import RecordingOverlay from "./RecordingOverlay";
import "@/i18n";
import { suppressCaretBrowsing } from "@/lib/caretBrowsing";
import { suppressBrowserContextMenu } from "@/lib/contextMenu";

suppressCaretBrowsing();
suppressBrowserContextMenu();

// Fonts — the overlay is its own window and loads Inter independently of the
// main app entry point.
import "@fontsource-variable/inter";
import "@fontsource/barlow/400.css";
import "@fontsource/barlow/500.css";
import "@fontsource/barlow/600.css";
import "@fontsource/barlow/700.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <RecordingOverlay />
  </React.StrictMode>,
);
