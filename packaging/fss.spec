Name: fss
Version: 0.4.0
Release: 1%{?dist}
Summary: File space scanner
License: MIT
URL: https://github.com/ikelll/fss
Source0: %{name}-%{version}.tar.gz
BuildRequires: rust-packaging
%description
Read-only file space scanner.
%prep
%autosetup
%build
cargo build --release --locked
%install
install -Dpm0755 target/release/fss %{buildroot}%{_bindir}/fss
%files
%{_bindir}/fss
