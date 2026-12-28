// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathViewfactor",
    products: [
        .library(name: "RiceMathViewfactor", targets: ["RiceMathViewfactor"]),
        .executable(name: "RiceMathViewfactorExample", targets: ["RiceMathViewfactorExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathViewfactor", path: "Sources/CRiceMathViewfactor"),
        .target(name: "RiceMathViewfactor", dependencies: ["CRiceMathViewfactor"]),
        .executableTarget(
            name: "RiceMathViewfactorExample", dependencies: ["RiceMathViewfactor"]),
        .testTarget(
            name: "RiceMathViewfactorTests", dependencies: ["RiceMathViewfactor"],
            path: "tests/RiceMathViewfactorTests"),
    ],
    swiftLanguageModes: [.v6]
)
