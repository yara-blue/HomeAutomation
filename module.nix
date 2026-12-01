{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.home-automation;
in
{
  options = {
    services.home-automation = {
      enable = lib.mkEnableOption "home-automation";
      package = {
        data-server = lib.mkOption {
          type = lib.types.package;
          default = pkgs.data-server;
        };
        brain = lib.mkOption {
          type = lib.types.package;
          default = pkgs.brain;
        };
      };
      user = lib.mkOption {
        type = lib.types.str;
        default = "ha";
      };
      group = lib.mkOption {
        type = lib.types.str;
        default = "ha";
      };
      mpdIp = lib.mkOption {
        type = lib.types.str;
        default = "127.0.0.1";
      };
      httpPort = lib.mkOption {
        type = lib.types.str;
        default = "34326";
      };
      mqttIp = lib.mkOption {
        type = lib.types.str;
        default = "127.0.0.1";
      };
      dataUpdateAddr = lib.mkOption {
        type = lib.types.str;
        default = "0.0.0.0:1234";
      };
      dataSubscribePort = lib.mkOption {
        type = lib.types.str;
        default = "1235";
      };
    };
  };

  config = lib.mkIf config.services.home-automation.enable {
    systemd.services.ha-data-server = {
      description = "Home automation data server";
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      wantedBy = [ "multi-user.target" ];

      environment = {
        RUST_BACKTRACE = "0";
        RUST_LOG = "info";
      };
      serviceConfig = {
        Type = "simple";
        ExecStart = "${lib.getExe cfg.package.data-server} --update-addr ${cfg.dataUpdateAddr} --subscribe-addr 0.0.0.0:${cfg.dataSubscribePort}";
        User = cfg.user;
        Group = cfg.group;
      };
    };

    systemd.services.ha-brain = {
      description = "Home automation brain";
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      wantedBy = [ "multi-user.target" ];

      environment = {
        RUST_BACKTRACE = "0";
        RUST_LOG = "warn";
      };
      serviceConfig = {
        Type = "simple";
        WorkingDirectory = "/home/ha";
        ExecStart = "${lib.getExe cfg.package.brain} --data-server 127.0.0.1:${cfg.dataSubscribePort} --mpd-ip ${cfg.mpdIp} --http-port ${cfg.httpPort} --mqtt-ip ${cfg.mqttIp}";
        StartLimitBurst = 2;
        Restart = "always";
        User = cfg.user;
        Group = cfg.group;
      };
    };

    users.users = lib.optionalAttrs (cfg.user == "ha") {
      ha = {
        group = cfg.group;
        isNormalUser = true;
      };
    };

    users.groups = lib.optionalAttrs (cfg.group == "ha") {
      ha = { };
    };
  };
}
