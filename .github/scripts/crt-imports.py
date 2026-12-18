import sys

import pefile

DYNAMIC_CRT = ("MSVCP", "VCRUNTIME", "VCCORLIB", "CONCRT")
RT_GROUP_ICON = 14


def inspect_pe(path):
    pe = pefile.PE(path, fast_load=True)
    pe.parse_data_directories(directories=[
        pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_IMPORT"],
        pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_DELAY_IMPORT"],
        pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_RESOURCE"],
    ])
    entries = getattr(pe, "DIRECTORY_ENTRY_IMPORT", []) + getattr(pe, "DIRECTORY_ENTRY_DELAY_IMPORT", [])
    dlls = sorted({entry.dll.decode() for entry in entries}, key=str.lower)
    res_dir = getattr(pe, "DIRECTORY_ENTRY_RESOURCE", None)
    has_icon = bool(
        res_dir
        and any(entry.id == RT_GROUP_ICON for entry in getattr(res_dir, "entries", []))
    )
    return dlls, has_icon


def main(paths):
    failed = False
    for path in paths:
        dlls, has_icon = inspect_pe(path)
        redist = [dll for dll in dlls if dll.upper().startswith(DYNAMIC_CRT)]
        print(path)
        for dll in dlls:
            print("  " + dll)
        if redist:
            print("  needs the Visual C++ Redistributable: " + ", ".join(redist))
            failed = True
        if path.lower().endswith(".exe") and not has_icon:
            print("  missing embedded RT_GROUP_ICON resource")
            failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
