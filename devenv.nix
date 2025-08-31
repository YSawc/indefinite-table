{ pkgs, inputs, ... }:

{
  packages = [
    inputs.fenix.packages.${pkgs.system}.complete.toolchain
    pkgs.wrk
    pkgs.libiconv
  ] ++ pkgs.lib.optionals pkgs.stdenv.isDarwin [
    pkgs.darwin.apple_sdk.frameworks.Security
    pkgs.darwin.apple_sdk.frameworks.CoreFoundation
    pkgs.darwin.apple_sdk.frameworks.SystemConfiguration
    pkgs.mariadb
  ];

  # MariaDB service
  services.mysql = {
    enable = true;
    package = pkgs.mariadb;
    
    initialDatabases = [
      {
        name = "structure_comparison";
      }
    ];
    
    ensureUsers = [
      {
        name = "dev";
        password = "dev";
        ensurePermissions = {
          "*.*" = "ALL PRIVILEGES";
        };
      }
    ];
    
    settings.mysqld = {
      port = 3306;
      bind-address = "127.0.0.1";
      default_authentication_plugin = "mysql_native_password";
    };
  };

  enterShell = ''
    echo "🦀 Rust development environment loaded"
    echo "📊 Structure column performance comparison project"
    echo "🐬 MariaDB available at localhost:3306"
    echo "📦 Database: structure_comparison"
    echo "👤 User: dev / Password: dev"
    echo "🛑 Stop MariaDB processes on exit"

    # Set up exit trap
    trap devenvStop EXIT
  '';
}