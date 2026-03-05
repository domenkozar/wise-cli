{ pkgs, ... }:

{
  packages = [ pkgs.dbus pkgs.pkg-config ];
  languages.rust.enable = true;
}
