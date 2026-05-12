/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ["./src/**/*.{js,jsx,ts,tsx}"],
  theme: {
    extend: {
      colors: {
        stellar: {
          blue: "#0E1F40",
          purple: "#7B2FBE",
          cyan: "#00C2FF",
          green: "#00D97E",
          red: "#FF4D4D",
        },
      },
    },
  },
  plugins: [],
};
