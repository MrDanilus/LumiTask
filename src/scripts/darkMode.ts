export function isDarkMode(): boolean {
  const darkMode = localStorage.getItem("darkMode"); 
  return darkMode === null 
    ? window.matchMedia('(prefers-color-scheme: dark)').matches 
    : darkMode === "true";
}
export function toggleDarkMode() {
  const isDark = isDarkMode();
  !isDark ? document.documentElement.classList.add('dark')
  : document.documentElement.classList.remove('dark');
  localStorage.setItem("darkMode", isDark ? "false" : "true");
}