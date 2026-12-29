import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import { getCurrentWindow } from "@tauri-apps/api/window"
import { App } from "./app"
import { AlertWindow } from "./components/alert-window"
import "./index.css"

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {getCurrentWindow().label === "alert" ? <AlertWindow /> : <App />}
  </StrictMode>
)
