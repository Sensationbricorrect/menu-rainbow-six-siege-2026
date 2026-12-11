"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'No Recoil': 'Preset No Recoil on the Rainbow Six Siege page.',
    'Gadget ESP': 'Preset Gadget ESP on the Rainbow Six Siege page.',
    'Aimbot': 'Rainbow Six Siege entry called Aimbot.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
# 7kg3-be69
