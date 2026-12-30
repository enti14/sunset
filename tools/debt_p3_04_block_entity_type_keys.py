#!/usr/bin/env python3
"""Give block-entity table fixtures their explicit native type membership."""

from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1] / 'crates'
FIXTURES = {
    'sunset-game-data/src/block_entity_types.rs': [
        ['mod:own', 'mod:other'], ['test:machine', 'test:single', 'test:empty'], ['test:machine'],
    ],
    'sunset-client/src/block_entity_item.rs': [['example:crate', 'example:tank']],
    'sunset-client/src/content_identity.rs': [[]],
    'sunset-client/src/structure_blocks.rs': [['test:machine']],
    'sunset-client/src/save.rs': [['test:machine', 'test:other']],
    'sunset-client/src/lan/chunks.rs': [['test:machine']] * 4,
    'sunset-client/src/lan/hub.rs': [['test:machine']],
    'sunset-client/src/game/network/remote/block_entity_data_tests.rs': [['notice:counter', 'notice:silent']],
    'sunset-client/src/game/administration/commands/data/mod_block_entity_tests.rs': [[None, 'fixture:replacement']],
    'sunset-client/tests/lan_bot.rs': [['test:machine_entity']],
    'sunset-command/src/item.rs': [['example:crate']],
}
CALL = re.compile(r'(BlockEntityTypes::new\(\n.*?\n)( +)\)', re.DOTALL)


def main():
    for name, rows in FIXTURES.items():
        path = ROOT / name
        text = path.read_text()
        matches = list(CALL.finditer(text))
        assert len(matches) == len(rows), name
        for match, keys in reversed(list(zip(matches, rows))):
            values = ', '.join(f'"{key}".into()' if key else 'ENTITY.to_owned()' for key in keys)
            pos = match.start(2)
            text = text[:pos] + f'{match[2]}    [{values}],\n' + text[pos:]
        path.write_text(text.replace(
            'BlockEntityTypes::new(BTreeMap::new(), Vec::new())',
            'BlockEntityTypes::new(BTreeMap::new(), Vec::new(), [])',
        ))


if __name__ == '__main__':
    main()
