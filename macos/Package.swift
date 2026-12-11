// swift-tools-version:6.0
// TBitKey for macOS — SwiftUI menu-bar app on top of the Rust core.
// Build the Rust library first (see build.sh), then `swift build`.
import PackageDescription

let rustLib = "../target/release"

let package = Package(
    name: "TBitKey",
    platforms: [.macOS(.v13)],
    targets: [
        // C module exposing core/include/tbitkey.h to Swift.
        .target(
            name: "CTBitKey",
            path: "Sources/CTBitKey",
            linkerSettings: [
                .unsafeFlags(["-L\(rustLib)"]),
                .linkedLibrary("tbitkey_core"),
            ]
        ),
        .executableTarget(
            name: "TBitKey",
            dependencies: ["CTBitKey"],
            path: "Sources/TBitKey"
        ),
    ],
    swiftLanguageVersions: [.v5]
)
