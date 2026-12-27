import { mount } from "svelte";

import "./app.css";
import App from "./App.svelte";
import { hub } from "./lib/hub.svelte.ts";
import { restoreTheme } from "./lib/theme.ts";

document.documentElement.dataset.theme = restoreTheme();
mount(App, { target: document.getElementById("app")! });
hub.start();
