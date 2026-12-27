export const themes = ["System", "Light", "Dark", "Midnight", "Dusk", "Grove"] as const;
export type Theme = (typeof themes)[number];

const key = "skep.theme";

export function restoreTheme(): Theme {
  try {
    const saved = localStorage.getItem(key);
    return themes.find((name) => name === saved) ?? "System";
  } catch {
    return "System";
  }
}

export function chooseTheme(name: Theme) {
  document.documentElement.dataset.theme = name;
  try {
    localStorage.setItem(key, name);
  } catch {
    // Storage can be disabled.
  }
}
