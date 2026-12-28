// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathParaxial",
    products: [
        .library(name: "RiceMathParaxial", targets: ["RiceMathParaxial"]),
        .executable(name: "RiceMathParaxialExample", targets: ["RiceMathParaxialExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathParaxial", path: "Sources/CRiceMathParaxial"),
        .target(name: "RiceMathParaxial", dependencies: ["CRiceMathParaxial"]),
        .executableTarget(name: "RiceMathParaxialExample", dependencies: ["RiceMathParaxial"]),
        .testTarget(
            name: "RiceMathParaxialTests",
            dependencies: ["RiceMathParaxial"],
            path: "tests/RiceMathParaxialTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
