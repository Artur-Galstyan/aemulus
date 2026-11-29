import { controls, view } from "./src/index.js";

controls(document.getElementById("controls"), location.origin);
await view(document.getElementById("sim"), location.origin);
