.PHONY: clean install uninstall

install: target/release/bRAC
	mkdir -p ~/.local/bin
	mkdir -p ~/.local/share/bRAC
	mkdir -p ~/.local/share/applications

	cp $< ~/.local/bin/bRAC
	chmod +x ~/.local/bin/bRAC
	cp misc/bRAC.png ~/.local/share/bRAC/icon.png

	version=$$(grep -m1 '^version' Cargo.toml | cut -d '"' -f2); \
	printf '[Desktop Entry]\n\
Name=bRAC\n\
Version=%s\n\
Type=Application\n\
Comment=better RAC client\n\
Icon=%s/.local/share/bRAC/icon.png\n\
Exec=%s/.local/bin/bRAC\n\
Categories=Network;\n\
StartupNotify=true\n\
Terminal=false\n\
X-GNOME-UsesNotifications=true\n' "$$version" "$$HOME" "$$HOME" \
> ~/.local/share/applications/ru.themixray.bRAC.desktop

uninstall:
	rm -rf ~/.config/bRAC ~/.local/share/bRAC
	rm -f ~/.local/share/applications/ru.themixray.bRAC.desktop
	rm -f ~/.local/bin/bRAC

target/release/bRAC:
	cargo build -r

clean:
	cargo clean
	rm -rf build
