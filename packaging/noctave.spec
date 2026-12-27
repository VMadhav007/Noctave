Name: noctave
Version: %{app_version}
Release: 1
Summary: Synchronized desktop lyrics
License: LicenseRef-Noctave
Requires: /usr/bin/curl, ca-certificates
AutoReqProv: yes

%description
Native GTK desktop lyrics with MPRIS playback controls and local LRC support.

%install
mkdir -p %{buildroot}
cp -a %{payload}/usr %{buildroot}/

%files
/usr/bin/noctave
/usr/lib/noctave
/usr/share/applications/noctave.desktop
/usr/share/icons/hicolor/256x256/apps/noctave.png
