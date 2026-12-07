export type Theme = "light" | "dark" | "system";

let currentTheme = $state<Theme>("system");

function applyTheme(theme: Theme): void {
	if (typeof window === "undefined") return;
	const root = document.documentElement;
	if (theme === "system") {
		const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
		root.classList.toggle("dark", prefersDark);
	} else {
		root.classList.toggle("dark", theme === "dark");
	}
}

function initSystemListener(): void {
	if (typeof window === "undefined") return;
	const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
	mediaQuery.addEventListener("change", () => {
		if (currentTheme === "system") {
			applyTheme("system");
		}
	});
}

if (typeof window !== "undefined") {
	initSystemListener();
	applyTheme("system");
}

export function setTheme(theme: Theme): void {
	currentTheme = theme;
	applyTheme(theme);
}

export function getTheme(): Theme {
	return currentTheme;
}

export const theme = {
	get current() {
		return currentTheme;
	},
};
