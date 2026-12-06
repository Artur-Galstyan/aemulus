import { networkInterfaces } from "node:os";
import { Bonjour } from "bonjour-service";
import { defineConfig } from "vite";

// Serves the SiLA servers found with mDNS (_sila._tcp) at /api/devices, because a browser can't do mDNS.
function silaDevices() {
  return {
    name: "sila-devices",
    configureServer(server) {
      const own = new Set(Object.values(networkInterfaces()).flat().map((i) => i.address));
      const devices = new Map();
      const bonjour = new Bonjour();
      const browser = bonjour.find({ type: "sila" }, (s) => {
        const address = s.addresses.find((a) => !a.includes(":")) ?? s.host;
        // A server on this machine may listen on 127.0.0.1 only, so don't use its LAN address.
        const host = own.has(address) ? "127.0.0.1" : address;
        devices.set(s.name, { name: s.txt?.server_name ?? s.name, url: `http://${host}:${s.port}` });
      });
      browser.on("down", (s) => devices.delete(s.name));
      server.httpServer?.on("close", () => bonjour.destroy());
      server.middlewares.use("/api/devices", (_, res) => {
        res.setHeader("content-type", "application/json");
        res.end(JSON.stringify([...devices.values()]));
      });
    },
  };
}

export default defineConfig({
  plugins: [silaDevices()],
  optimizeDeps: { exclude: ["@mujoco/mujoco"] },
  server: {
    proxy: {
      "/aemulus.sim.v1.SimService": "http://127.0.0.1:50051",
    },
  },
});
