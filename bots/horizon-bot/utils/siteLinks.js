const publicSiteUrl = 'https://horizoninterstellar.com';

module.exports = {
    verificationUrl: `${publicSiteUrl}/login`,
    operationUrl: (id) => `${publicSiteUrl}/portal/operations/${encodeURIComponent(id)}`,
};
