import xml.etree.ElementTree as ET

from protobuf import DescService
from protobuf._file_registry import create_file_registry
from protobuf.wkt.google.protobuf.descriptor_pb import (
    DescriptorProto,
    FieldDescriptorProto,
    FileDescriptorProto,
    MethodDescriptorProto,
    ServiceDescriptorProto,
)

from aemulus.sila2 import SiLAFramework_pb

SILA = ".sila2.org.silastandard."
NS = "{http://www.sila-standard.org}"
OPTIONAL = FieldDescriptorProto.Label.OPTIONAL
REPEATED = FieldDescriptorProto.Label.REPEATED
MESSAGE = FieldDescriptorProto.Type.MESSAGE


def _kid(node: ET.Element | None, tag: str) -> ET.Element | None:
    return None if node is None else node.find(NS + tag)


def _data_type(node: ET.Element) -> ET.Element:
    dt = node.find(NS + "DataType")
    assert dt is not None
    return dt


def _text(node: ET.Element, tag: str) -> str:
    return (node.findtext(NS + tag) or "").strip()


def feature_service(fdl: str) -> DescService:
    """Builds the gRPC service of a SiLA feature from its FDL, with the rules of xslt/fdl2proto.xsl.

    This is some XML AI generated BS, no idea how this works
    """
    feature = ET.fromstring(fdl)
    id = _text(feature, "Identifier")
    version = feature.get("FeatureVersion", "").split(".")[0]
    category = feature.get("Category", "none")
    pkg = f"sila2.{feature.get('Originator')}.{category}.{id.lower()}.v{version}"

    def is_list(dt: ET.Element) -> bool:
        constrained = _kid(dt, "Constrained")
        if _kid(dt, "List") is not None:
            return True
        return constrained is not None and is_list(_data_type(constrained))

    def type_name(dt: ET.Element, parent: str, name: str) -> str:
        if _kid(dt, "Basic") is not None:
            return SILA + _text(dt, "Basic")
        for wrapper in ("Constrained", "List"):
            if (inner := _kid(dt, wrapper)) is not None:
                return type_name(_data_type(inner), parent, name)
        if _kid(dt, "DataTypeIdentifier") is not None:
            return f".{pkg}.DataType_{_text(dt, 'DataTypeIdentifier')}"
        return f".{parent}.{name}_Struct"

    def message(name: str, nodes: list[ET.Element], full: str) -> DescriptorProto:
        nested, fields = [], []
        for i, node in enumerate(nodes):
            dt = _data_type(node)
            n = _text(node, "Identifier")
            struct = _kid(dt, "Structure")
            if struct is None:
                struct = _kid(_kid(_kid(dt, "List"), "DataType"), "Structure")
            if struct is not None:
                elements = struct.findall(NS + "Element")
                nested.append(message(f"{n}_Struct", elements, f"{full}.{n}_Struct"))
            fields.append(
                FieldDescriptorProto(
                    name=n,
                    json_name=n,
                    number=i + 1,
                    label=REPEATED if is_list(dt) else OPTIONAL,
                    type=MESSAGE,
                    type_name=type_name(dt, full, n),
                )
            )
        return DescriptorProto(name=name, nested_type=nested, field=fields)

    def rpc(name: str, input: str, output: str, stream: bool = False):
        return MethodDescriptorProto(
            name=name, input_type=input, output_type=output, server_streaming=stream
        )

    messages: list[DescriptorProto] = []
    methods: list[MethodDescriptorProto] = []

    def add(name: str, nodes: list[ET.Element]) -> None:
        messages.append(message(name, nodes, f"{pkg}.{name}"))

    for definition in feature.findall(NS + "DataTypeDefinition"):
        add(f"DataType_{_text(definition, 'Identifier')}", [definition])
    for command in feature.findall(NS + "Command"):
        c = _text(command, "Identifier")
        intermediate = command.findall(NS + "IntermediateResponse")
        add(f"{c}_Parameters", command.findall(NS + "Parameter"))
        add(f"{c}_Responses", command.findall(NS + "Response"))
        if intermediate:
            add(f"{c}_IntermediateResponses", intermediate)
        params, responses = f".{pkg}.{c}_Parameters", f".{pkg}.{c}_Responses"
        if _text(command, "Observable") == "No":
            methods.append(rpc(c, params, responses))
            continue
        uuid = SILA + "CommandExecutionUUID"
        methods.append(rpc(c, params, SILA + "CommandConfirmation"))
        methods.append(rpc(f"{c}_Info", uuid, SILA + "ExecutionInfo", True))
        if intermediate:
            methods.append(
                rpc(
                    f"{c}_Intermediate", uuid, f".{pkg}.{c}_IntermediateResponses", True
                )
            )
        methods.append(rpc(f"{c}_Result", uuid, responses))
    for prop in feature.findall(NS + "Property"):
        observable = _text(prop, "Observable") == "Yes"
        p = f"{'Subscribe' if observable else 'Get'}_{_text(prop, 'Identifier')}"
        add(f"{p}_Parameters", [])
        add(f"{p}_Responses", [prop])
        methods.append(
            rpc(p, f".{pkg}.{p}_Parameters", f".{pkg}.{p}_Responses", observable)
        )

    framework = SiLAFramework_pb.desc()
    file = FileDescriptorProto(
        name=f"sila2/{id}.proto",
        package=pkg,
        syntax="proto3",
        dependency=[framework.name],
        message_type=messages,
        service=[ServiceDescriptorProto(name=id, method=methods)],
    )
    registry = create_file_registry(
        file, lambda name: framework if name == framework.name else None
    )
    service = registry.service(f"{pkg}.{id}")
    assert service is not None
    return service
