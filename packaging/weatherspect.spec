Name:           weatherspect
Version:        %{?version}%{!?version:2.0.0}
Release:        1%{?dist}
Summary:        ASCII weather simulation for the terminal
License:        GPL-2.0-or-later
URL:            https://github.com/Jmainguy/weatherspect
Vendor:         Jmainguy
Packager:       Jonathan Seth Mainguy <jon@soh.re>

%description
WeatherSpect is a self-contained Rust terminal weather animation inspired by
Kirk Baucom's original WeatherSpect. It uses Open-Meteo for current weather and
includes animated clouds, precipitation, trees, animals, vehicles, and seasonal
visitors without a Perl runtime.

%prep
%install
install -Dpm0755 %{_sourcedir}/weatherspect %{buildroot}%{_bindir}/weatherspect
install -Dpm0644 %{_sourcedir}/LICENSE %{buildroot}%{_licensedir}/%{name}/LICENSE

%files
%license %{_licensedir}/%{name}/LICENSE
%{_bindir}/weatherspect

%changelog
* Mon Aug 24 2026 Jonathan Seth Mainguy <jon@soh.re> - 2.0.0-1
- Initial Rust port using Open-Meteo
