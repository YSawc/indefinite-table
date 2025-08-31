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
  ];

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
      {
        name = "dev";
        password = "dev";
        ensurePermissions = {
          "structure_comparison.*" = "ALL PRIVILEGES";
        };
      }
    ];
    settings = {
      mysqld = {
        # Basic settings for development
        bind-address = "127.0.0.1";
        port = 3306;
        # Disable some features for faster startup
        skip-name-resolve = true;
        # Reduce memory usage
        innodb_buffer_pool_size = "128M";
        max_connections = 50;
        # Authentication settings
        default_authentication_plugin = "mysql_native_password";
      };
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