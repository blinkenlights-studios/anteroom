// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "Anteroom",
    platforms: [.macOS(.v14)],
    targets: [
        .executableTarget(name: "Anteroom"),
        .testTarget(name: "AnteroomTests", dependencies: ["Anteroom"])
    ]
)
