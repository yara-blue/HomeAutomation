{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.data-server;
in
{
  options = {
    services.data-server = {
      enable = lib.mkEnableOption "data-server";
      package = lib.mkOption {
        type = lib.types.package;
        default = pkgs.data-server;
      };
      user = lib.mkOption {
        type = lib.types.str;
        default = "ha";
      };
      group = lib.mkOption {
        type = lib.types.str;
        default = "ha";
      };
      update-addr = lib.mkOption {
        type = lib.types.str;
        default = "0.0.0.0:1234";
      };
      subscribe-addr = lib.mkOption {
        type = lib.types.str;
        default = "0.0.0.0:1235";
      };
    };
  };

  config = lib.mkIf config.services.data-server.enable {
    systemd.services.data-server = {
      description = "Data server";
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      wantedBy = [ "multi-user.target" ];

      serviceConfig = {
        Type = "simple";
        ExecStart = "${lib.getExe cfg.package} --update-addr ${cfg.update-addr} --subscribe-addr ${cfg.subscribe-addr}";
        User = cfg.user;
        Group = cfg.group;
      };
    };

    users.users = lib.optionalAttrs (cfg.user == "ha") {
      ha = {
        group = cfg.group;
        isSystemUser = true;
      };
    };

    users.groups = lib.optionalAttrs (cfg.group == "ha") {
      ha = { };
    };
  };
}
