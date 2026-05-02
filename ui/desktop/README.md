# cognix Desktop App

Native desktop app for cognix built with [Electron](https://www.electronjs.org/) and [ReactJS](https://react.dev/). 

# Building and running
cognix uses [Hermit](https://github.com/cashapp/hermit) to manage dependencies, so you will need to have it installed and activated.

```
git clone git@github.com:aaif-cognix/cognix.git
cd cognix
source ./bin/activate-hermit
cd ui/desktop
pnpm install
pnpm run start
```

## Platform-specific build requirements

### Linux
For building on Linux distributions, you'll need additional system dependencies:

**Debian/Ubuntu:**
```bash
sudo apt install dpkg fakeroot
```

**Arch/Manjaro:**
```bash
sudo pacman -S dpkg fakeroot
```

**Fedora/RHEL:**
```bash
sudo dnf install dpkg-dev fakeroot
```

# Building notes

This is an electron forge app, using vite and react.js. `cognixd` runs as multi process binaries on each window/tab similar to chrome.

## Building for different platforms

### macOS
`pnpm run bundle:default` will give you a cognix.app/zip which is signed/notarized but only if you set up the env vars as per `forge.config.ts` (you can empty out the section on osxSign if you don't want to sign it) - this will have all defaults.

`pnpm run bundle:preconfigured` will make a cognix.app/zip signed and notarized, but use the following:

```python
            f"        process.env.COGNIX_PROVIDER__TYPE = '{os.getenv("COGNIX_BUNDLE_TYPE")}';",
            f"        process.env.COGNIX_PROVIDER__HOST = '{os.getenv("COGNIX_BUNDLE_HOST")}';",
            f"        process.env.COGNIX_PROVIDER__MODEL = '{os.getenv("COGNIX_BUNDLE_MODEL")}';"
```

This allows you to set for example COGNIX_PROVIDER__TYPE to be "databricks" by default if you want (so when people start cognix.app - they will get that out of the box). There is no way to set an api key in that bundling as that would be a terrible idea, so only use providers that can do oauth (like databricks can), otherwise stick to default cognix.

### Linux
For Linux builds, first ensure you have the required system dependencies installed (see above), then:

1. Build the Rust backend:
```bash
cd ../..  # Go to project root
cargo build --release -p cognix-server
```

2. Copy the server binary to the expected location:
```bash
mkdir -p src/bin
cp ../../target/release/cognixd src/bin/
```

3. Build the application:
```bash
# For ZIP distribution (works on all Linux distributions)
pnpm run make --targets=@electron-forge/maker-zip

# For DEB package (Debian/Ubuntu)
pnpm run make --targets=@electron-forge/maker-deb

# For Flatpak (requires flatpak and flatpak-builder)
pnpm run make --targets=@electron-forge/maker-flatpak
```

The built application will be available in:
- ZIP: `out/make/zip/linux/x64/cognix-linux-x64-{version}.zip`
- DEB: `out/make/deb/x64/cognix_{version}_amd64.deb`
- Flatpak: `out/make/flatpak/x86_64/*.flatpak`
- Executable: `out/cognix-linux-x64/cognix`

### Windows
Use the existing Windows build process as documented.


# Running with cognixd server from source

Set `VITE_START_EMBEDDED_SERVER=yes` to no in `.env`.
Run `cargo run -p cognix-server` from parent dir.
`pnpm run start` will then run against this.
You can try server directly with `./test.sh`
