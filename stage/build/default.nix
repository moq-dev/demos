{ pkgs, moqTools }:
let
  inherit (pkgs) lib;
  python = pkgs.python312;
  pythonPackages = pkgs.python312Packages;

  # moq-rs is intentionally fetched as a wheel.  The wheel is pure Python, while
  # moq-ffi is the pinned native binding that it declares.  Keeping both hashes
  # here makes the producer closure independent of a mutable PyPI resolver.
  moq-ffi = pythonPackages.buildPythonPackage {
    pname = "moq-ffi";
    version = "0.22.11";
    src = pkgs.fetchurl {
      url = "https://files.pythonhosted.org/packages/bf/a9/4bccddbe6140b85f081a18282481b3b9e3d43dc29fe412071fbc7daffbf7/moq_ffi-0.22.11-py3-none-manylinux_2_28_x86_64.whl";
      hash = "sha256-dBK7V6Z8f+qOLmq5zcNnoDBfaYfy05JNVoORCnLEo/4=";
    };
    format = "wheel";
    nativeBuildInputs = [ pkgs.autoPatchelfHook ];
    buildInputs = [ pkgs.stdenv.cc.cc.lib pkgs.stdenv.cc.libc ];
    pythonImportsCheck = [ "moq_ffi" ];
    dontCheck = true;
  };

  moq-rs = pythonPackages.buildPythonPackage {
    pname = "moq-rs";
    version = "0.22.1";
    src = pkgs.fetchurl {
      url = "https://files.pythonhosted.org/packages/a4/e0/1ad72f1c85557a9760d711b4f68bb5091a8b7f172014d23ebc47890c82ef/moq_rs-0.22.1-py3-none-any.whl";
      hash = "sha256-y7+yQND3WfsqQNeoBOj7oYSaYZBHBDA4ATJSDdXXYXI=";
    };
    format = "wheel";
    propagatedBuildInputs = [ moq-ffi ];
    dontCheck = true;
  };

  stage-app = pythonPackages.buildPythonPackage {
    pname = "moq-stage-mujoco";
    version = "0.1.0";
    src = ../mujoco;
    pyproject = true;
    nativeBuildInputs = [ pythonPackages.setuptools pythonPackages.pythonRelaxDepsHook ];
    propagatedBuildInputs = [ moq-rs pythonPackages.mujoco pythonPackages.numpy pythonPackages.av ];
    # nixpkgs currently provides MuJoCo 4.1.0.  Its Python API is compatible
    # with this producer, and relaxing only the lower metadata bound keeps the
    # image pinned instead of asking a network resolver for a newer wheel.
    pythonRelaxDeps = [ "mujoco" ];
    doCheck = false;
  };

  # Keep the interpreter closure explicit.  Applications intentionally do not
  # expose their propagated inputs through `withPackages`, and omitting these
  # would make the container lose PyAV at runtime.
  runtime = python.withPackages (_: [ stage-app moq-rs moq-ffi pythonPackages.mujoco pythonPackages.numpy pythonPackages.av ]);

  stage-supervisor = pkgs.writeShellApplication {
    name = "stage-supervisor";
    runtimeInputs = [ runtime pkgs.coreutils ];
    text = builtins.readFile ../run/supervisor.sh;
  };

  stage-sanity = pkgs.writeShellApplication {
    name = "stage-sanity";
    runtimeInputs = [ runtime pkgs.coreutils ];
    text = builtins.readFile ../run/sanity.sh;
  };

  stage-headless = pkgs.runCommand "stage-headless" { } ''
    ${lib.getExe stage-sanity} 2>&1 | tee $out
  '';

  stage-image = pkgs.dockerTools.streamLayeredImage {
    name = "moq-stage-mujoco";
    tag = "latest";
    contents = [ stage-supervisor stage-sanity pkgs.dockerTools.caCertificates ];
    extraCommands = "mkdir -m 1777 tmp";
    config = {
      Entrypoint = [ "stage-supervisor" ];
      WorkingDir = "/tmp";
    };
  };
in
{
  inherit stage-app stage-headless stage-image stage-sanity stage-supervisor;
}
