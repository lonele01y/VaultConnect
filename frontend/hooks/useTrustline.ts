'use client';
import useSWR from 'swr';
import { useState } from 'react';
import { signTransaction } from '@stellar/freighter-api';
import { fetchBalances } from '@/lib/stellarReads';
import { HORIZON_URL, NETWORK_PASSPHRASE, VCT_ISSUER } from '@/lib/config';

export const useTrustline = (publicKey: string) => {
  const { data, mutate, isLoading } = useSWR(
    publicKey ? ['balances', publicKey] : null,
    ([, pk]: [string, string]) => fetchBalances(pk),
    { refreshInterval: 5000 }
  );

  const [isAdding, setIsAdding] = useState(false);
  const [addError, setAddError] = useState<string | null>(null);

  const addTrustline = async () => {
    if (!publicKey) return;
    setIsAdding(true);
    setAddError(null);

    try {
      // 1. Dynamic import of Stellar SDK
      const { Horizon, TransactionBuilder, Operation, Asset } = await import('@stellar/stellar-sdk');

      // 2. Load account from Horizon
      const server = new Horizon.Server(HORIZON_URL);
      const account = await server.loadAccount(publicKey);

      // 3. Build a changeTrust transaction
      const vctAsset = new Asset('VCT', VCT_ISSUER);
      const tx = new TransactionBuilder(account, {
        fee: '10000',
        networkPassphrase: NETWORK_PASSPHRASE,
      })
        .addOperation(
          Operation.changeTrust({
            asset: vctAsset,
            limit: '1000000',
          })
        )
        .setTimeout(180)
        .build();

      // 4. Sign with Freighter (v2 returns a plain XDR string)
      const signedXDR = await signTransaction(tx.toXDR(), {
        networkPassphrase: NETWORK_PASSPHRASE,
      });

      if (!signedXDR) throw new Error('Freighter did not return a signed transaction');

      // 5. Submit to Horizon
      const signedTx = TransactionBuilder.fromXDR(signedXDR, NETWORK_PASSPHRASE);
      const response = await server.submitTransaction(signedTx);

      // 6. Refresh balance/trustline data
      await mutate();
      return (response as unknown as { hash: string }).hash;
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setAddError(msg);
      console.error('[useTrustline] addTrustline failed:', msg, err);
      throw err;
    } finally {
      setIsAdding(false);
    }
  };

  return {
    hasTrustline: data?.hasTrustline || false,
    vctBalance: data?.vctBalance || '0',
    vctLimit: data?.vctLimit || '0',
    isLoading,
    isAdding,
    addError,
    addTrustline,
  };
};
