%global app_id org.hexmoss.Tally
# Line-table debuginfo preserves -debuginfo/-debugsource packages with half the link memory.
%global rustflags_debuginfo 1

Name:           tally
# The release workflow and Copr set Version to the tag they build.
Version:        0.2.2
Release:        1%{?dist}
Summary:        Do arithmetic

# Own crate: GPL-3.0-or-later.
# Statically linked dependency breakdown is installed in LICENSE.dependencies.
License:        (0BSD OR Apache-2.0 OR MIT) AND Apache-2.0 AND (Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT) AND (Apache-2.0 OR GPL-2.0-only) AND (Apache-2.0 OR MIT) AND (Apache-2.0 OR MIT OR Zlib) AND BSD-2-Clause AND BSD-3-Clause AND GPL-3.0-or-later AND ISC AND MIT AND (MIT OR Unlicense) AND Unicode-3.0 AND Zlib
URL:            https://github.com/hexmoss-dev/tally
Source0:        %{url}/archive/refs/tags/v%{version}.tar.gz#/%{name}-%{version}.tar.gz
# Offline vendored crate sources produced for each tagged release.
Source1:        %{url}/releases/download/v%{version}/%{name}-%{version}-vendor.tar.xz

# Matches the architectures supported by the meridian runtime packages.
ExclusiveArch:  x86_64 aarch64 riscv64

BuildRequires:  appstream
BuildRequires:  cargo-rpm-macros >= 24
BuildRequires:  desktop-file-utils
BuildRequires:  gcc
BuildRequires:  rust >= 1.92
BuildRequires:  pkgconfig(fontconfig)
BuildRequires:  pkgconfig(wayland-client)
BuildRequires:  pkgconfig(xkbcommon)

# Tally runs in a meridian session; ash loads libvulkan.so.1 dynamically at run time.
Requires:       meridian
Requires:       vulkan-loader%{?_isa}
Requires:       hicolor-icon-theme

%description
Tally is a desktop calculator written in Rust. It evaluates expressions with
exact base-10 arithmetic, operator precedence, parentheses, percentages, sign
toggling, live previews while typing, full keyboard and clipboard support, and
a toggleable calculation history.

%prep
%autosetup -n %{name}-%{version} -b 1
%cargo_prep -v vendor
# Upstream crates occasionally ship executable source files whose #![...]
# attributes trip brp-mangle-shebangs when copied into debugsource.
find vendor -type f \( -name '*.rs' -o -name '*.c' -o -name '*.h' \) -perm /111 -exec chmod -x {} +

%build
%{cargo_build}

%cargo_license_summary
%{cargo_license} > LICENSE.dependencies
%cargo_vendor_manifest
chmod 0644 LICENSE.dependencies cargo-vendor.txt

%install
install -Dpm 0755 target/rpm/tally %{buildroot}%{_bindir}/tally

install -Dpm 0644 data/%{app_id}.desktop \
  %{buildroot}%{_datadir}/applications/%{app_id}.desktop
install -Dpm 0644 data/%{app_id}.metainfo.xml \
  %{buildroot}%{_metainfodir}/%{app_id}.metainfo.xml
install -Dpm 0644 data/icons/hicolor/scalable/apps/%{app_id}.svg \
  %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/%{app_id}.svg
install -Dpm 0644 data/icons/hicolor/symbolic/apps/%{app_id}-symbolic.svg \
  %{buildroot}%{_datadir}/icons/hicolor/symbolic/apps/%{app_id}-symbolic.svg

# English strings are compiled in; tag runtime Fluent catalogs with %%lang.
: > %{name}.lang
for catalog in locale/*/tally.ftl; do
  lang=$(basename "$(dirname "$catalog")")
  [ "$lang" = "en-US" ] && continue
  rpm_lang="${lang//-/_}"
  install -Dpm 0644 "$catalog" "%{buildroot}%{_datadir}/locale/${lang}/tally.ftl"
  echo "%%lang(${rpm_lang}) %{_datadir}/locale/${lang}/tally.ftl" >> %{name}.lang
done
sort -u -o %{name}.lang %{name}.lang
# Clear inherited setgid or default ACL bits on staged directories.
find %{buildroot} -type d -exec chmod 00755 {} +

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/%{app_id}.desktop
appstreamcli validate --no-net --pedantic %{buildroot}%{_metainfodir}/%{app_id}.metainfo.xml
test -x %{buildroot}%{_bindir}/tally

%files -f %{name}.lang
%license LICENSE
%license LICENSE.dependencies
%license cargo-vendor.txt
%doc README.md docs
%{_bindir}/tally
%{_datadir}/applications/%{app_id}.desktop
%{_metainfodir}/%{app_id}.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/%{app_id}.svg
%{_datadir}/icons/hicolor/symbolic/apps/%{app_id}-symbolic.svg

%changelog
* Fri Jan 01 2027 sachesi <xsachesi@pm.me> - 0.2.2-1
- Build against meridian-toolkit and meridian-i18n 0.12.1
- Add openSUSE OBS and Arch AUR packaging

* Wed Dec 30 2026 sachesi <xsachesi@pm.me> - 0.2.1-1
- Build against meridian-toolkit and meridian-i18n 0.11.2

* Wed Dec 30 2026 sachesi <xsachesi@pm.me> - 0.2.0-1
- Publish Edit and View menus through the global menu bar and fold them into the window menu when inactive
- Build against meridian-toolkit and meridian-i18n 0.11.0

* Tue Dec 29 2026 sachesi <xsachesi@pm.me> - 0.1.1-1
- Clamp window size to fixed 340x520 dimensions and dismiss history drawer on Clear History
- Handle parenthesized percentage sign toggling, bound clipboard paste length, and clamp display rounding
- Build against meridian-toolkit and meridian-i18n 0.10.0

* Sat Dec 26 2026 sachesi <xsachesi@pm.me> - 0.1.0-1
- Initial Fedora package for Tally under org.hexmoss.Tally
- Build with cargo-rpm-macros against meridian-toolkit and meridian-i18n 0.9.0
