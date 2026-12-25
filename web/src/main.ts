import { mount } from "svelte";

import "./app.css";
import App from "./App.svelte";
import { hub } from "./lib/hub.svelte.ts";

mount(App, { target: document.getElementById("app")! });
hub.start();
