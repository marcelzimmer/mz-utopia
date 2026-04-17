# Maintainer: Marcel Zimmer <https://www.marcelzimmer.de>
pkgname=mz-utopia
pkgver=1.0.0
pkgrel=1
pkgdesc="HAMURABI-Strategiespiel – Rust-Port des klassischen CPC-464-Klassikers"
arch=('x86_64')
url="https://github.com/marcelzimmer/mz-utopia"
license=('MIT')
depends=('gcc-libs')
source=("${pkgname}-${pkgver}.zip::https://github.com/marcelzimmer/mz-utopia/releases/download/v${pkgver}/mz-utopia-linux-x86_64.zip")
sha256sums=('9ea95d665b27ccdff84e57b48ea32c6ff3319788dc20aeb0d667b3e91a63c5ce')

package() {
    cd "$srcdir"

    install -Dm755 mz-utopia "$pkgdir/usr/bin/mz-utopia"

    install -Dm644 icon.png "$pkgdir/usr/share/icons/hicolor/256x256/apps/mz-utopia.png"

    install -Dm644 /dev/stdin "$pkgdir/usr/share/applications/mz-utopia.desktop" << EOF
[Desktop Entry]
Name=MZ-UTOPIA
Comment=MZ-UTOPIA – HAMURABI-Strategiespiel
Exec=mz-utopia
Icon=mz-utopia
Type=Application
Categories=Game;StrategyGame;
Terminal=false
EOF
}
