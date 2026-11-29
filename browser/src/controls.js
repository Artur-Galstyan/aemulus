import { createClient } from "@connectrpc/connect";
import { createGrpcWebTransport } from "@connectrpc/connect-web";
import { Pf400 } from "./gen/sila2/Pf400_pb.js";
import { Pipetting } from "./gen/sila2/Pipetting_pb.js";
import { ShakerController } from "./gen/sila2/ShakerController_pb.js";
import { Starlet } from "./gen/sila2/Starlet_pb.js";
import { TipHandling } from "./gen/sila2/TipHandling_pb.js";

export const services = [Pf400, Starlet, Pipetting, TipHandling, ShakerController];

const SILA = "sila2.org.silastandard.";
const FINISHED = 2; // ExecutionInfo.CommandStatus: finishedSuccessfully = 2, finishedWithError = 3

export function device(service, baseUrl) {
  return createClient(service, createGrpcWebTransport({ baseUrl, useBinaryFormat: true }));
}

// ponytail: a device is "in the scene" if its proxied port answers; a device list from the sim server would be exact
export async function isUp(service, baseUrl) {
  const res = await fetch(`${baseUrl}/${service.typeName}/Probe`, {
    method: "POST",
    headers: { "content-type": "application/grpc-web+proto" },
  }).catch(() => null);
  return res?.headers.get("grpc-status") != null;
}

export async function controls(root, baseUrl, overrides = {}) {
  for (const service of services) {
    if (await isUp(service, baseUrl)) root.append(panel(service, device(service, baseUrl), overrides));
  }
}

export function panel(service, client, overrides = {}) {
  const box = el("fieldset", { className: "device" }, el("legend", { textContent: service.name }));
  for (const method of service.methods) {
    if (/_(Info|Result)$/.test(method.name)) continue;
    const render =
      overrides[`${service.name}.${method.name}`] ??
      (method.methodKind === "server_streaming" ? subscription : command);
    box.append(render(client, method, service));
  }
  return box;
}

export function command(client, method, service) {
  const inputs = method.input.fields.map(input);
  const status = el("output");
  const button = el("button", { textContent: method.name });
  button.onclick = async () => {
    status.value = "running";
    const params = Object.fromEntries(inputs.map((i) => [i.field.localName, i.read()]));
    try {
      status.value = await run(client, method, service, params);
    } catch (e) {
      status.value = e.rawMessage ?? e.message;
    }
  };
  return el("div", { className: "command" }, button, ...inputs.map((i) => i.el), status);
}

export function subscription(client, method) {
  const out = el("output");
  (async () => {
    try {
      for await (const res of client[method.localName]({})) out.value = show(method.output, res);
    } catch (e) {
      out.value = e.rawMessage ?? e.message;
    }
  })();
  return el(
    "div",
    { className: "subscription" },
    el("span", { textContent: method.name.replace(/^Subscribe_/, "") + " " }),
    out,
  );
}

export function input(field) {
  const type = field.message?.typeName.slice(SILA.length);
  const box = el("input", {
    type: type === "Boolean" ? "checkbox" : "number",
    step: type === "Real" ? "any" : "1",
    placeholder: field.name,
  });
  const read = () => ({
    value: type === "Boolean" ? box.checked : type === "Integer" ? BigInt(box.value || 0) : Number(box.value),
  });
  return { field, el: el("label", { title: field.name }, field.name + " ", box), read };
}

export async function run(client, method, service, params) {
  const res = await client[method.localName](params);
  if (method.output.typeName !== SILA + "CommandConfirmation") return show(method.output, res);
  const sibling = (suffix) => service.methods.find((m) => m.name === method.name + suffix);
  const uuid = res.commandExecutionUUID;
  for await (const info of client[sibling("_Info").localName](uuid)) {
    if (info.commandStatus >= FINISHED) break;
  }
  const result = sibling("_Result");
  return show(result.output, await client[result.localName](uuid));
}

function show(schema, msg) {
  return schema.fields.map((f) => `${f.name}=${msg[f.localName]?.value}`).join(" ") || "done";
}

function el(tag, props, ...children) {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children);
  return node;
}
