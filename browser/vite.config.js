import { defineConfig } from "vite";

// ponytail: ports match examples/collision_demo.py, edit them for your lab
export default defineConfig({
  optimizeDeps: { exclude: ["@mujoco/mujoco"] },
  server: {
    proxy: {
      "/aemulus.sim.v1.SimService": "http://127.0.0.1:50051",
      "/sila2.dev.arturgalstyan.robots.pf400.v1.Pf400": "http://127.0.0.1:50052",
      "/sila2.dev.arturgalstyan.liquidhandlers": "http://127.0.0.1:50053",
    },
  },
});
