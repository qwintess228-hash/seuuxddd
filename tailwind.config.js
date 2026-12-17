/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{vue,js,ts,jsx,tsx}"],
  theme: { extend: {
    colors: {
      surface: "rgb(var(--surface) / <alpha-value>)", card: "rgb(var(--card) / <alpha-value>)",
      edge: "rgb(var(--edge) / <alpha-value>)", ink: "rgb(var(--ink) / <alpha-value>)",
      muted: "rgb(var(--muted) / <alpha-value>)", accent: "rgb(var(--accent) / <alpha-value>)"
    },
    borderRadius: { bento: "1.25rem" },
    boxShadow: { glass: "0 20px 60px rgba(0,0,0,.35)" }
  }},
  plugins: []
};