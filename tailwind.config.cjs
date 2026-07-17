/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ["./index.html", "./src/**/*.{vue,ts}"] ,
  theme: {
    extend: {
      colors: {
        "devsec-bg": "#0b1220",
        "devsec-panel": "#1a2332",
        "devsec-accent": "#3b82f6"
      }
    }
  },
  plugins: []
};
