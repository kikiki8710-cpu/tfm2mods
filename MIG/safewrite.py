import io, json, os, time


def save(path, D):
    tmp = path + '.tmp'
    with io.open(tmp, 'w', encoding='utf-8', newline='') as f:
        f.write(json.dumps(D, ensure_ascii=False, indent=1))
    for k in range(60):
        try:
            os.replace(tmp, path); return
        except PermissionError:
            time.sleep(0.5)
    raise
