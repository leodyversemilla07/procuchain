import { describe, expect, it } from 'vite-plus/test';
import { truncateAtWord } from '@/lib/utils';

describe('truncateAtWord', () => {
    it('keeps labels that fit and omits the title', () => {
        expect(truncateAtWord('Awarded', 7)).toEqual({ label: 'Awarded' });
        expect(truncateAtWord(null, 7)).toEqual({ label: '' });
    });

    it('cuts at the last word boundary and preserves the full label as the title', () => {
        expect(truncateAtWord('Submission and Opening of Bids', 20)).toEqual({
            label: 'Submission and…',
            title: 'Submission and Opening of Bids',
        });
    });

    it('cuts at the character limit when there is no word boundary', () => {
        expect(truncateAtWord('Procurement', 6)).toEqual({ label: 'Procur…', title: 'Procurement' });
    });
});
