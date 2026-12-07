{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "fss";
  version = "0.4.0";
  src = ./.;
  cargoLock.lockFile = ./Cargo.lock;
  meta = { description = "Read-only file space scanner"; license = lib.licenses.mit; };
}
