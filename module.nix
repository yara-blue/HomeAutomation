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
        data-store = lib.mkOption {
          type = lib.types.package;
          default = pkgs.data-store;
        };
        log-store = lib.mkOption {
          type = lib.types.package;
          default = pkgs.log-store;
        };
        zigbee-bridge = lib.mkOption {
          type = lib.types.package;
          default = pkgs.zigbee-bridge;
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
      dataServerUpdatePort = lib.mkOption {
        type = lib.types.str;
        default = "1234";
      };
      dataServerSubscribePort = lib.mkOption {
        type = lib.types.str;
        default = "1235";
      };
      dataDir = lib.mkOption {
        type = lib.types.str;
        default = "data";
      };
      logDir = lib.mkOption {
        type = lib.types.str;
        default = "sensor-logs";
      };
      dataStoreClientPort = lib.mkOption {
        type = lib.types.str;
        default = "1236";
      };
      logStoreClientPort = lib.mkOption {
        type = lib.types.str;
        default = "1237";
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
        ExecStart = "${lib.getExe cfg.package.data-server} --update-addr 0.0.0.0:${cfg.dataServerUpdatePort} --subscribe-addr 0.0.0.0:${cfg.dataServerSubscribePort}";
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
        ExecStart = "${lib.getExe cfg.package.brain} --data-server 127.0.0.1:${cfg.dataServerSubscribePort} --mpd-ip ${cfg.mpdIp} --http-port ${cfg.httpPort} --mqtt-ip ${cfg.mqttIp}";
        StartLimitBurst = 2;
        Restart = "always";
        User = cfg.user;
        Group = cfg.group;
      };
    };

    systemd.services.ha-data-store = {
      description = "Home automation data store";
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
        ExecStart = "${lib.getExe cfg.package.data-store} --data-dir ${cfg.dataDir} run --data-server 127.0.0.1:${cfg.dataServerSubscribePort} --client-port ${cfg.dataStoreClientPort}";
        User = cfg.user;
        Group = cfg.group;
      };
    };

    systemd.services.ha-log-store = {
      description = "Home automation log store";
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      wantedBy = [ "multi-user.target" ];

      environment = {
        RUST_BACKTRACE = "0";
        RUST_LOG = "info";
      };
      serviceConfig = {
        Type = "simple";
        WorkingDirectory = "/home/ha";
        ExecStart = "${lib.getExe cfg.package.log-store} --data-server 127.0.0.1:${cfg.dataServerSubscribePort} --client-port ${cfg.logStoreClientPort} --log-dir ${cfg.logDir}";
        User = cfg.user;
        Group = cfg.group;
      };
    };

    systemd.services.ha-zigbee-bridge = {
      description = "Home automation zigbee bridge";
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      wantedBy = [ "multi-user.target" ];

      environment = {
        RUST_BACKTRACE = "0";
        RUST_LOG = "info";
      };
      serviceConfig = {
        Type = "simple";
        WorkingDirectory = "/home/ha";
        ExecStart = "${lib.getExe cfg.package.zigbee-bridge} --data-server-subscribe 127.0.0.1:${cfg.dataServerSubscribePort} --data-server-update 127.0.0.1:${cfg.dataServerUpdatePort} --mqtt-ip ${cfg.mqttIp}";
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
