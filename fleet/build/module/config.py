def can_build(env, platform):
    return platform == "linuxbsd" and env["vulkan"]


def configure(env):
    pass
